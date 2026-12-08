use super::*;

const HIDE_ID: &str = "version = 1\n[tables.t.fields.id]\nmode = \"hidden\"\n";

/// `t` (id hidden or not), `u` pointing at `t`, and a junction `tu`.
fn rowid_schema(id: i64) -> String {
    format!(
        "CREATE TABLE t(id INTEGER PRIMARY KEY, x TEXT);
         CREATE TABLE u(id INTEGER PRIMARY KEY, name TEXT, t_id INTEGER REFERENCES t(id));
         CREATE TABLE tu(t_id INTEGER NOT NULL REFERENCES t(id),
                         u_id INTEGER NOT NULL REFERENCES u(id),
                         PRIMARY KEY(t_id, u_id));
         INSERT INTO t VALUES({id}, NULL);
         INSERT INTO u VALUES(1, 'U one', {id});
         INSERT INTO tu VALUES({id}, 1);"
    )
}

fn display(s: &Session, table: &str) -> String {
    s.table_views()
        .iter()
        .find(|t| t.name == table)
        .unwrap()
        .display_name
        .clone()
}

/// Every label reachable for `t` from the session, with `secret` absent.
fn check_all(sess: &Session, t_key: &ObjectKey, u_key: &ObjectKey, secret: &str) {
    let name = display(sess, "t");
    let mut seen: Vec<String> = Vec::new();
    // list items and the picker (the FK target's list)
    let page = sess.list("t", &lq(None, 0, 10)).unwrap();
    seen.extend(page.items.iter().map(|i| i.label.clone()));
    // the object label
    let o = sess.object("t", t_key).unwrap();
    seen.push(o.label.clone());
    // an FK link label from another table
    let u = sess.object("u", u_key).unwrap();
    let link = field(&u, "t_id").link.clone().unwrap();
    seen.push(link.label.clone().unwrap());
    // an m2m option, from the other side
    let m = sess
        .m2m_options("u", Some(u_key), "m2m:tu", &mq(None, 0, 10))
        .unwrap();
    assert!(m.items[0].linked);
    seen.extend(m.items.iter().map(|i| i.label.clone()));
    assert_eq!(seen.len(), 4);
    for label in &seen {
        assert_eq!(label, &name);
        assert!(!label.contains(secret));
    }
    // t's own view never carries its hidden id (u's FK column is u's own visible value)
    let json = format!("{:?}", (&o.fields, &o.label, &link));
    let json = json.replace(&format!("{t_key:?}"), "");
    assert!(!json.contains(secret), "{json}");
}

#[test]
fn fallback_label_hides_hidden_rowid_alias() {
    let fx = Fixture::new(&rowid_schema(7777), Some(HIDE_ID));
    let sess = fx.session();
    check_all(&sess, &rk(7777), &rk(1), "7777");
}

#[test]
fn fallback_label_hides_hidden_without_rowid_pk() {
    let fx = Fixture::new(
        "CREATE TABLE t(k TEXT PRIMARY KEY, x TEXT) WITHOUT ROWID;
         CREATE TABLE u(id INTEGER PRIMARY KEY, name TEXT, t_id TEXT REFERENCES t(k));
         CREATE TABLE tu(t_id TEXT NOT NULL REFERENCES t(k),
                         u_id INTEGER NOT NULL REFERENCES u(id),
                         PRIMARY KEY(t_id, u_id));
         INSERT INTO t VALUES('sekrit-pk', NULL);
         INSERT INTO u VALUES(1, 'U one', 'sekrit-pk');
         INSERT INTO tu VALUES('sekrit-pk', 1);",
        Some("version = 1\n[tables.t.fields.k]\nmode = \"hidden\"\n"),
    );
    let sess = fx.session();
    check_all(&sess, &pk("sekrit-pk"), &rk(1), "sekrit-pk");
}

#[test]
fn fallback_label_shows_visible_key() {
    let fx = Fixture::new(&rowid_schema(7777), None);
    let sess = fx.session();
    let name = display(&sess, "t");
    let page = sess.list("t", &lq(None, 0, 10)).unwrap();
    assert_eq!(labels(&page), [format!("{name} #7777")]);
    assert_eq!(
        sess.object("t", &rk(7777)).unwrap().label,
        format!("{name} #7777")
    );
}

#[test]
fn blob_key_row_is_listed_but_unknown() {
    let fx = Fixture::new(
        "CREATE TABLE b(k BLOB PRIMARY KEY, x TEXT) WITHOUT ROWID;
         INSERT INTO b VALUES(X'4445414442454546', NULL);",
        None,
    );
    let sess = fx.session();
    let page = sess.list("b", &lq(None, 0, 10)).unwrap();
    assert_eq!(page.total, 1);
    assert!(!page.items[0].label.contains("4445"));
    assert!(!page.items[0].label.contains("DEAD"));
    let key = page.items[0].key.clone();
    assert!(matches!(
        sess.object("b", &key),
        Err(SessionError::UnknownObject)
    ));
}

#[test]
fn non_utf8_text_key_fails_gracefully() {
    let fx = Fixture::new(
        "CREATE TABLE t(k TEXT PRIMARY KEY, name TEXT) WITHOUT ROWID;
         CREATE TABLE c(id INTEGER PRIMARY KEY, t_k TEXT REFERENCES t(k));
         INSERT INTO t VALUES(CAST(X'66ff67' AS TEXT), 'T');
         INSERT INTO c VALUES(1, CAST(X'66ff67' AS TEXT));",
        None,
    );
    let sess = fx.session();
    let page = sess.list("t", &lq(None, 0, 10)).unwrap();
    assert_eq!(page.total, 1);
    assert!(matches!(
        sess.object("t", &page.items[0].key),
        Err(SessionError::UnknownObject)
    ));
    let c = sess.object("c", &rk(1)).unwrap();
    let f = field(&c, "t_k");
    assert_eq!(f.problem, Some(ValueProblem::DanglingReference));
    assert!(f.link.as_ref().is_none_or(|l| l.key.is_none()));
}

const DOT: &str = " \u{b7} ";

/// `ab` is a listed junction (a rowid table with data) of `a` and `b`.
const AB: &str = "CREATE TABLE a(id INTEGER PRIMARY KEY, name TEXT);
    CREATE TABLE b(id INTEGER PRIMARY KEY, name TEXT);
    CREATE TABLE ab(id INTEGER PRIMARY KEY, a_id INTEGER REFERENCES a(id),
                    b_id INTEGER REFERENCES b(id), note TEXT, position INTEGER,
                    UNIQUE (a_id, b_id));
    INSERT INTO a VALUES (1, 'Alpha'), (2, 'Beta');
    INSERT INTO b VALUES (1, 'Bravo'), (2, '');";

fn ab_list(fx: &Fixture) -> Vec<String> {
    let page = fx.session().list("ab", &lq(None, 0, 50)).unwrap();
    page.items.into_iter().map(|i| i.label).collect()
}

#[test]
fn junction_rows_named_by_sides() {
    let fx = Fixture::example();
    let sess = fx.session();
    let p = sess.list("contribution", &lq(None, 0, 50)).unwrap();
    assert_eq!(p.total, 3);
    assert_eq!(
        labels(&p),
        [
            format!("The Quiet Harbour{DOT}Okafor, Tomas"),
            format!("Salt and Iron{DOT}Castellan, Mira"),
            format!("Maps of Nowhere{DOT}Lindqvist, Ada"),
        ]
    );
    let o = sess.object("contribution", &p.items[0].key).unwrap();
    assert_eq!(o.label, format!("The Quiet Harbour{DOT}Okafor, Tomas"));
    let book = field(&o, "book_id").link.as_ref().unwrap();
    assert_eq!(book.label.as_deref(), Some("The Quiet Harbour"));
}

#[test]
fn junction_side_missing_shows_key() {
    let fx = Fixture::example();
    fx.exec("INSERT INTO contribution (book_id, author_id, role) VALUES (9, 1, 'editor');");
    let sess = fx.session();
    let p = sess.list("contribution", &lq(None, 0, 50)).unwrap();
    assert_eq!(p.total, 4);
    assert_eq!(labels(&p)[3], format!("book #9{DOT}Lindqvist, Ada"));
    let o = sess.object("contribution", &p.items[3].key).unwrap();
    assert_eq!(o.label, format!("book #9{DOT}Lindqvist, Ada"));
    assert_eq!(
        field(&o, "book_id").problem,
        Some(ValueProblem::DanglingReference)
    );
}

#[test]
fn junction_empty_side_label_shows_key() {
    let fx = Fixture::new(
        &format!("{AB} INSERT INTO ab VALUES (1, 1, 2, 'x', 1);"),
        Some("version = 1\n[many_to_many.ab]\n"),
    );
    assert_eq!(ab_list(&fx), [format!("Alpha{DOT}b #2")]);
}

#[test]
fn junction_sides_without_labels_name_their_tables() {
    let fx = Fixture::new(
        &format!(
            "{AB} UPDATE a SET name = NULL; UPDATE b SET name = NULL;
             INSERT INTO ab VALUES (1, 1, 2, 'x', 1);"
        ),
        Some("version = 1\n[many_to_many.ab]\n"),
    );
    assert_eq!(ab_list(&fx), [format!("a #1{DOT}b #2")]);
}

#[test]
fn junction_side_hidden_identity_shows_table_name() {
    // b's id is hidden and its label is empty: the table's name, never "#2".
    let fx = Fixture::new(
        &format!("{AB} INSERT INTO ab VALUES (1, 1, 2, 'x', 1);"),
        Some("version = 1\n[many_to_many.ab]\n[tables.b.fields.id]\nmode = \"hidden\"\n"),
    );
    assert_eq!(ab_list(&fx), [format!("Alpha{DOT}b")]);
    // A hidden relation column: a label found for the row still wins over the
    // table's name; a dangling value shows the table's name, never the key.
    let fx = Fixture::new(
        &format!("{AB} INSERT INTO ab VALUES (1, 1, 1, 'x', 1);"),
        Some("version = 1\n[many_to_many.ab]\n[tables.ab.fields.a_id]\nmode = \"hidden\"\n"),
    );
    assert_eq!(ab_list(&fx), [format!("Alpha{DOT}Bravo")]);
    fx.exec("UPDATE ab SET a_id = 7;");
    assert_eq!(ab_list(&fx), [format!("a{DOT}Bravo")]);
}

#[test]
fn junction_null_side_left_out() {
    let fx = Fixture::new(
        &format!(
            "{AB} INSERT INTO ab VALUES (1, 1, NULL, 'x', 1), (2, NULL, 1, 'x', 1), (3, NULL, NULL, 'x', 1);"
        ),
        Some("version = 1\n[many_to_many.ab]\n"),
    );
    // Both NULL: the existing fallback.
    assert_eq!(ab_list(&fx), ["Alpha", "Bravo", "ab #3"]);
}

#[test]
fn junction_configured_label_wins_and_falls_back() {
    let rows = "INSERT INTO ab VALUES (1, 1, 1, 'editor', NULL), (2, 2, 1, 'translator', 4), (3, 2, 2, 'x', NULL);";
    let fx = Fixture::new(
        &format!("{AB} {rows}"),
        Some("version = 1\n[many_to_many.ab]\n[tables.ab]\nlabel = \"{note}\"\n"),
    );
    assert_eq!(ab_list(&fx), ["editor", "translator", "x"]);
    let fx = Fixture::new(
        &format!("{AB} {rows}"),
        Some("version = 1\n[many_to_many.ab]\n[tables.ab]\nlabel = \"{position}\"\n"),
    );
    assert_eq!(
        ab_list(&fx),
        [
            // NULLs sort first, then 4.
            format!("Alpha{DOT}Bravo"),
            format!("Beta{DOT}b #2"),
            "4".to_owned(),
        ]
    );
}

#[test]
fn junction_name_column_is_not_a_label() {
    let fx = Fixture::new(
        "CREATE TABLE a(id INTEGER PRIMARY KEY, name TEXT);
         CREATE TABLE b(id INTEGER PRIMARY KEY, name TEXT);
         CREATE TABLE ab(a_id INTEGER REFERENCES a(id), b_id INTEGER REFERENCES b(id),
                         name TEXT, PRIMARY KEY (a_id, b_id));
         INSERT INTO a VALUES (1, 'Alpha'); INSERT INTO b VALUES (1, 'Bravo');
         INSERT INTO ab VALUES (1, 1, 'junction name');",
        Some("version = 1\n[many_to_many.ab]\n"),
    );
    assert_eq!(ab_list(&fx), [format!("Alpha{DOT}Bravo")]);
}

#[test]
fn junction_label_queries_are_batched() {
    use crate::session::read::side_plan;
    let fx = Fixture::example();
    let sess = fx.session();
    let model = &sess.model;
    let rt = model.table("contribution").unwrap();
    let st = &model.schema().tables[rt.schema_index];
    let cells = |b: i64, a: i64| {
        vec![
            crate::session::cell::Cell::Integer(b),
            crate::session::cell::Cell::Integer(a),
        ]
    };
    let columns = [
        st.column("book_id").unwrap(),
        st.column("author_id").unwrap(),
    ];
    let rows: Vec<_> = [(1, 2), (1, 3), (2, 2)]
        .iter()
        .map(|&(b, a)| {
            crate::session::cell::Row::new(st.columns.len(), &columns, false, &cells(b, a))
        })
        .collect();
    let refs: Vec<_> = rows.iter().collect();
    let plan = side_plan(model, rt, &refs);
    assert_eq!(plan.len(), 2);
    // One IN per side, each with that side's distinct values.
    assert_eq!(plan[0].query.sql.matches(" IN (").count(), 1);
    assert_eq!(plan[0].query.params.len(), 2);
    assert_eq!(plan[1].query.params.len(), 2);
    // Another table: none.
    let book = model.table("book").unwrap();
    assert!(side_plan(model, book, &refs).is_empty());
    // No rows: none.
    assert!(side_plan(model, rt, &[]).is_empty());
}
