//! The only module that assembles SQL text. Names arrive as `&Ident` and are
//! quoted with `Ident::quoted`; every value is a bound parameter.

use rusqlite::types::Value;

use crate::schema::Ident;

/// The listed table's alias; a fixed literal, never a database name.
const T: &str = "t";
/// The junction's alias.
const J: &str = "j";
/// The side table's alias in a side search.
const S: &str = "s";

/// SQL text and its parameters, in order of appearance.
pub(super) struct Query {
    pub sql: String,
    pub params: Vec<Value>,
}

/// "A junction row joins this row to that one": the junction row's `this`
/// column equals `this_value` and its `other` column equals the listed
/// table's `other_key` column.
pub(super) struct Link<'a> {
    pub junction: &'a Ident,
    pub junction_this: &'a Ident,
    pub junction_other: &'a Ident,
    pub other_key: &'a Ident,
    pub this_value: Value,
}

/// One side of a junction row for a search: the side table's rows that the
/// junction column points at, and the side table's search columns.
#[derive(Clone)]
pub(super) struct SideSearch<'a> {
    pub side_table: &'a Ident,
    /// The side-table column the junction column references.
    pub side_key: &'a Ident,
    /// The junction's (the listed table's) relation column.
    pub column: &'a Ident,
    /// The side table's search columns.
    pub search: Vec<&'a Ident>,
}

pub(super) enum Filter<'a> {
    /// `column = value`.
    Eq(&'a Ident, Value),
    /// Any column contains the text, `LIKE` with `%`, `_` and `\` escaped.
    Search(Vec<&'a Ident>, String),
    /// Only rows joined by a junction row.
    Linked(Link<'a>),
    /// `column IN (values)`; no row when `values` is empty.
    In(&'a Ident, Vec<Value>),
    /// Some side's referenced row has a search column that contains the
    /// text, escaped as in `Search`.
    SideSearch(Vec<SideSearch<'a>>, String),
}

pub(super) struct Select<'a> {
    pub table: &'a Ident,
    pub columns: Vec<&'a Ident>,
    /// When set, rows add a trailing 0/1 column: is the row linked.
    pub linked_flag: Option<Link<'a>>,
    pub filters: Vec<Filter<'a>>,
    /// Column and `descending`.
    pub order: Vec<(&'a Ident, bool)>,
    pub page: Option<(u32, u32)>,
}

fn escape_like(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('%');
    for c in text.chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

fn column(alias: &str, name: &Ident) -> String {
    format!("{alias}.{}", name.quoted())
}

fn exists(link: Link<'_>, params: &mut Vec<Value>) -> String {
    params.push(link.this_value);
    format!(
        "EXISTS (SELECT 1 FROM {} AS {J} WHERE {} = ? AND {} = {})",
        link.junction.quoted(),
        column(J, link.junction_this),
        column(J, link.junction_other),
        column(T, link.other_key),
    )
}

fn side_exists(side: &SideSearch<'_>, pattern: &str, params: &mut Vec<Value>) -> String {
    let any: Vec<String> = side
        .search
        .iter()
        .map(|c| {
            params.push(Value::Text(pattern.to_owned()));
            format!("{} LIKE ? ESCAPE '\\'", column(S, c))
        })
        .collect();
    format!(
        "EXISTS (SELECT 1 FROM {} AS {S} WHERE {} = {} AND ({}))",
        side.side_table.quoted(),
        column(S, side.side_key),
        column(T, side.column),
        any.join(" OR "),
    )
}

impl<'a> Select<'a> {
    pub(super) fn new(table: &'a Ident) -> Self {
        Select {
            table,
            columns: Vec::new(),
            linked_flag: None,
            filters: Vec::new(),
            order: Vec::new(),
            page: None,
        }
    }

    /// `FROM ... WHERE ...` and its parameters.
    fn tail(filters: Vec<Filter<'_>>, table: &Ident, params: &mut Vec<Value>) -> String {
        let mut out = format!(" FROM {} AS {T}", table.quoted());
        let mut conds = Vec::new();
        for f in filters {
            match f {
                Filter::Eq(c, v) => {
                    params.push(v);
                    conds.push(format!("{} = ?", column(T, c)));
                }
                Filter::Search(cols, text) => {
                    let pattern = escape_like(&text);
                    let any: Vec<String> = cols
                        .iter()
                        .map(|c| {
                            params.push(Value::Text(pattern.clone()));
                            format!("{} LIKE ? ESCAPE '\\'", column(T, c))
                        })
                        .collect();
                    if any.is_empty() {
                        conds.push("0".to_owned());
                    } else {
                        conds.push(format!("({})", any.join(" OR ")));
                    }
                }
                Filter::Linked(link) => conds.push(exists(link, params)),
                Filter::In(c, values) => {
                    if values.is_empty() {
                        conds.push("0".to_owned());
                    } else {
                        let marks = vec!["?"; values.len()].join(", ");
                        params.extend(values);
                        conds.push(format!("{} IN ({marks})", column(T, c)));
                    }
                }
                Filter::SideSearch(sides, text) => {
                    let pattern = escape_like(&text);
                    let any: Vec<String> = sides
                        .iter()
                        .filter(|s| !s.search.is_empty())
                        .map(|s| side_exists(s, &pattern, params))
                        .collect();
                    if any.is_empty() {
                        conds.push("0".to_owned());
                    } else {
                        conds.push(format!("({})", any.join(" OR ")));
                    }
                }
            }
        }
        if !conds.is_empty() {
            out.push_str(" WHERE ");
            out.push_str(&conds.join(" AND "));
        }
        out
    }

    pub(super) fn rows(self) -> Query {
        let mut params = Vec::new();
        let mut items: Vec<String> = self.columns.iter().map(|c| column(T, c)).collect();
        if let Some(link) = self.linked_flag {
            items.push(exists(link, &mut params));
        }
        let mut sql = format!("SELECT {}", items.join(", "));
        sql.push_str(&Self::tail(self.filters, self.table, &mut params));
        if !self.order.is_empty() {
            let terms: Vec<String> = self
                .order
                .iter()
                .map(|(c, desc)| format!("{} {}", column(T, c), if *desc { "DESC" } else { "ASC" }))
                .collect();
            sql.push_str(" ORDER BY ");
            sql.push_str(&terms.join(", "));
        }
        if let Some((limit, offset)) = self.page {
            sql.push_str(" LIMIT ? OFFSET ?");
            params.push(Value::Integer(i64::from(limit)));
            params.push(Value::Integer(i64::from(offset)));
        }
        Query { sql, params }
    }

    pub(super) fn count(self) -> Query {
        let mut params = Vec::new();
        let mut sql = "SELECT count(*)".to_owned();
        sql.push_str(&Self::tail(self.filters, self.table, &mut params));
        Query { sql, params }
    }
}

/// `UPDATE <table> SET <col> = ?, ... WHERE <col> = ? AND ...`; the set
/// values come first in the parameters.
pub(super) fn update(
    table: &Ident,
    sets: Vec<(&Ident, Value)>,
    wheres: Vec<(&Ident, Value)>,
) -> Query {
    let mut params = Vec::new();
    let mut assigns = Vec::new();
    for (c, v) in sets {
        assigns.push(format!("{} = ?", c.quoted()));
        params.push(v);
    }
    let mut conds = Vec::new();
    for (c, v) in wheres {
        conds.push(format!("{} = ?", c.quoted()));
        params.push(v);
    }
    Query {
        sql: format!(
            "UPDATE {} SET {} WHERE {}",
            table.quoted(),
            assigns.join(", "),
            conds.join(" AND ")
        ),
        params,
    }
}

/// `DELETE FROM <table> WHERE <col> = ? AND ...`.
pub(super) fn delete(table: &Ident, wheres: Vec<(&Ident, Value)>) -> Query {
    let mut params = Vec::new();
    let mut conds = Vec::new();
    for (c, v) in wheres {
        conds.push(format!("{} = ?", c.quoted()));
        params.push(v);
    }
    Query {
        sql: format!(
            "DELETE FROM {} WHERE {}",
            table.quoted(),
            conds.join(" AND ")
        ),
        params,
    }
}

/// `INSERT INTO <table> (<cols>) VALUES (?, ...)`, or `DEFAULT VALUES`.
pub(super) fn insert(table: &Ident, values: Vec<(&Ident, Value)>) -> Query {
    if values.is_empty() {
        return Query {
            sql: format!("INSERT INTO {} DEFAULT VALUES", table.quoted()),
            params: Vec::new(),
        };
    }
    let cols: Vec<String> = values.iter().map(|(c, _)| c.quoted()).collect();
    let marks = vec!["?"; values.len()].join(", ");
    Query {
        sql: format!(
            "INSERT INTO {} ({}) VALUES ({marks})",
            table.quoted(),
            cols.join(", ")
        ),
        params: values.into_iter().map(|(_, v)| v).collect(),
    }
}

/// `PRAGMA schema_version`: changes whenever the schema does.
pub(super) fn schema_version(conn: &rusqlite::Connection) -> rusqlite::Result<i64> {
    conn.query_row("PRAGMA schema_version", [], |r| r.get(0))
}

/// `PRAGMA data_version`: changes, on this connection, whenever another
/// connection commits to the database.
pub(super) fn data_version(conn: &rusqlite::Connection) -> rusqlite::Result<i64> {
    conn.query_row("PRAGMA data_version", [], |r| r.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::schema::{introspect, Schema};

    fn schema() -> Schema {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("t.db");
        rusqlite::Connection::open(&p)
            .unwrap()
            .execute_batch(
                "CREATE TABLE a (id INTEGER PRIMARY KEY, name TEXT, title TEXT);
                 CREATE TABLE b (id INTEGER PRIMARY KEY, name TEXT);
                 CREATE TABLE ab (a_id INTEGER, b_id INTEGER);",
            )
            .unwrap();
        introspect(&Database::open(&p).unwrap()).unwrap()
    }

    fn table<'a>(s: &'a Schema, name: &str) -> &'a crate::schema::Table {
        s.tables.iter().find(|t| t.name.as_str() == name).unwrap()
    }

    fn col<'a>(t: &'a crate::schema::Table, name: &str) -> &'a Ident {
        &t.columns[t.column(name).unwrap()].name
    }

    #[test]
    fn in_filter_binds_every_value_in_order() {
        let s = schema();
        let a = table(&s, "a");
        let id = col(a, "id");
        let mut sel = Select::new(&a.name);
        sel.columns = vec![id];
        sel.filters = vec![Filter::In(id, vec![Value::Integer(1), Value::Integer(2)])];
        let q = sel.rows();
        assert_eq!(
            q.sql,
            "SELECT t.\"id\" FROM \"a\" AS t WHERE t.\"id\" IN (?, ?)"
        );
        assert_eq!(q.params, vec![Value::Integer(1), Value::Integer(2)]);
    }

    #[test]
    fn in_filter_without_values_matches_nothing() {
        let s = schema();
        let a = table(&s, "a");
        let mut sel = Select::new(&a.name);
        sel.filters = vec![Filter::In(col(a, "id"), Vec::new())];
        assert_eq!(sel.count().sql, "SELECT count(*) FROM \"a\" AS t WHERE 0");
    }

    #[test]
    fn side_search_has_one_exists_per_side_and_escapes() {
        let s = schema();
        let (a, b, ab) = (table(&s, "a"), table(&s, "b"), table(&s, "ab"));
        let mut sel = Select::new(&ab.name);
        sel.filters = vec![Filter::SideSearch(
            vec![
                SideSearch {
                    side_table: &a.name,
                    side_key: col(a, "id"),
                    column: col(ab, "a_id"),
                    search: vec![col(a, "name"), col(a, "title")],
                },
                SideSearch {
                    side_table: &b.name,
                    side_key: col(b, "id"),
                    column: col(ab, "b_id"),
                    search: vec![col(b, "name")],
                },
            ],
            "50%".to_owned(),
        )];
        let q = sel.count();
        assert_eq!(
            q.sql,
            "SELECT count(*) FROM \"ab\" AS t WHERE (\
             EXISTS (SELECT 1 FROM \"a\" AS s WHERE s.\"id\" = t.\"a_id\" AND \
             (s.\"name\" LIKE ? ESCAPE '\\' OR s.\"title\" LIKE ? ESCAPE '\\')) OR \
             EXISTS (SELECT 1 FROM \"b\" AS s WHERE s.\"id\" = t.\"b_id\" AND \
             (s.\"name\" LIKE ? ESCAPE '\\')))"
        );
        assert_eq!(q.params, vec![Value::Text("%50\\%%".to_owned()); 3]);
    }
}
