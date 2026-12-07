//! Test data for this crate's unit tests, written out in full so no test reads
//! a file from the repository. Only compiled for tests.

/// An example library database: run on an empty SQLite database.
pub const SCHEMA: &str = r"-- Example library database for the Database Manager. Run on an empty SQLite
-- database; `example.toml` is the matching config.
PRAGMA foreign_keys = ON;

CREATE TABLE publisher (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, country TEXT);
CREATE TABLE author (id INTEGER PRIMARY KEY, first_name TEXT NOT NULL, last_name TEXT NOT NULL,
                     born INTEGER, internal_note TEXT);
CREATE TABLE book (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  isbn TEXT NOT NULL UNIQUE,
  author_id INTEGER NOT NULL REFERENCES author(id) ON DELETE CASCADE,
  publisher_id INTEGER REFERENCES publisher(id) ON DELETE RESTRICT,
  format TEXT NOT NULL DEFAULT 'paperback',
  pages INTEGER,
  price REAL,
  in_print BOOLEAN NOT NULL DEFAULT 1,
  audio_length INTEGER,
  summary TEXT,
  revision INTEGER NOT NULL DEFAULT 1);
CREATE TABLE genre (code TEXT PRIMARY KEY, name TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE book_genre (
  book_id INTEGER NOT NULL REFERENCES book(id) ON DELETE CASCADE,
  genre_code TEXT NOT NULL REFERENCES genre(code) ON DELETE CASCADE,
  PRIMARY KEY (book_id, genre_code)) WITHOUT ROWID;
CREATE TABLE contribution (
  book_id INTEGER NOT NULL REFERENCES book(id) ON DELETE CASCADE,
  author_id INTEGER NOT NULL REFERENCES author(id) ON DELETE CASCADE,
  role TEXT NOT NULL DEFAULT 'editor',
  position INTEGER,
  PRIMARY KEY (book_id, author_id)) WITHOUT ROWID;
CREATE TABLE member (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT,
                     active BOOLEAN NOT NULL DEFAULT 1);
CREATE TABLE loan (
  id INTEGER PRIMARY KEY,
  book_id INTEGER NOT NULL REFERENCES book(id) ON DELETE CASCADE,
  member_id INTEGER REFERENCES member(id) ON DELETE SET NULL,
  loan_period INTEGER NOT NULL DEFAULT 1209600,
  returned INTEGER NOT NULL DEFAULT 0);
CREATE TABLE audit_log (id INTEGER PRIMARY KEY, message TEXT NOT NULL);

INSERT INTO publisher (id, name, country) VALUES
  (1, 'Northwind Press', 'Canada'),
  (2, 'Harbour Books', NULL);
INSERT INTO author (id, first_name, last_name, born, internal_note) VALUES
  (1, 'Ada', 'Lindqvist', 1961, 'prefers email'),
  (2, 'Tomas', 'Okafor', 1975, NULL),
  (3, 'Mira', 'Castellan', 1988, NULL);
INSERT INTO book (id, title, isbn, author_id, publisher_id, format, pages, price, in_print,
                  audio_length, summary, revision) VALUES
  (1, 'The Quiet Harbour', '9780000000011', 1, 1, 'hardcover', 320, 24.5, 1, 27000, 'A novel.', 1),
  (2, 'Salt and Iron', '9780000000028', 2, 1, 'paperback', 210, 12.0, 1, NULL, NULL, 2),
  (3, 'Maps of Nowhere', '9780000000035', 3, 2, 'ebook', NULL, 7.99, 1, 18900, NULL, 1),
  (4, 'A Short Winter', '9780000000042', 1, NULL, 'paperback', 150, 9.5, 0, NULL, NULL, 3),
  (5, 'Lanterns', '9780000000059', 2, 2, 'hardcover', 410, 29.0, 1, NULL, 'Poems.', 1);
INSERT INTO genre (code, name) VALUES
  ('fiction', 'Fiction'),
  ('poetry', 'Poetry'),
  ('history', 'History'),
  ('sci-fi', 'Science fiction');
INSERT INTO book_genre (book_id, genre_code) VALUES
  (1, 'fiction'), (2, 'fiction'), (2, 'history'), (3, 'sci-fi'), (5, 'poetry');
INSERT INTO contribution (book_id, author_id, role, position) VALUES
  (1, 2, 'editor', NULL),
  (2, 3, 'translator', 1),
  (3, 1, 'illustrator', NULL);
INSERT INTO member (id, name, email, active) VALUES
  (1, 'Priya Raman', 'priya@example.org', 1),
  (2, 'Jonas Weber', NULL, 1),
  (3, 'Lena Fischer', 'lena@example.org', 0);
INSERT INTO loan (id, book_id, member_id, loan_period, returned) VALUES
  (1, 1, 1, 1209600, 0),
  (2, 2, 2, 604800, 1),
  (3, 3, NULL, 1209600, 0),
  (4, 5, 3, 2592000, 1);
INSERT INTO audit_log (id, message) VALUES
  (1, 'database created'),
  (2, 'seed data loaded');
";

/// The Database Manager config that goes with [`SCHEMA`].
pub const EXAMPLE: &str = r#"# Database Manager config for the library database in schema.sql.
#
# The database supplies table structure, column types and foreign keys. This
# file is an overlay: it says what is editable, read-only or hidden, and adds
# labels, bounds and durations. Anything it does not mention is editable
# (except columns that can never be edited, such as a rowid).

version = 1

# What applies to every table, field and many-to-many relation not mentioned
# below. These are the built-in values, written out for the reader. To make the
# whole database read-only unless stated otherwise, use one line instead:
#   table_mode = "read-only"
[defaults]
table_mode = "editable"
field_mode = "editable"
relation_mode = "editable"

# --- author ---------------------------------------------------------------
[tables.author]
display_name = "Authors"
object_name = "author"                     # "New author"
label = "{last_name}, {first_name}"        # an author's title in lists and links
order_by = ["last_name", "first_name"]
allow_delete = true                        # off unless asked for

[tables.author.fields.first_name]
min_length = 1
max_length = 100

[tables.author.fields.last_name]
min_length = 1
max_length = 100

[tables.author.fields.born]
min = 1000
max = 2100

[tables.author.fields.internal_note]
mode = "hidden"                            # never shown

# --- book -----------------------------------------------------------------
[tables.book]
description = "Every title the press publishes, in print or not"
object_name = "book"
label = "{title}"
allow_delete = true
field_order = ["title", "author_id", "isbn", "format"]   # these first

[tables.book.fields.title]
max_length = 200

[tables.book.fields.isbn]
mode = "create-only"                       # set when creating, read-only after
display_name = "ISBN"
help = "13 digits, starting 978 or 979."
pattern = '97[89][0-9]{10}'                # the whole value must match

[tables.book.fields.author_id]
display_name = "Author"

[tables.book.fields.publisher_id]
display_name = "Publisher"

[tables.book.fields.format]
allowed = [
  { value = "hardcover", label = "Hardcover" },
  { value = "paperback", label = "Paperback" },
  { value = "ebook", label = "E-book" },
]

[tables.book.fields.pages]
tooltip = "Pages in the print edition"
min = 1
max = 10000

[tables.book.fields.price]
min = 0.0
max = 1000.0

[tables.book.fields.in_print]
display_name = "In print"

# A duration is stored as an integer count of its unit (here seconds) and
# shown as, for example, 7h30m.
[tables.book.fields.audio_length]
type = "duration"
unit = "seconds"
min = "1m"
max = "100h"
display_name = "Audiobook length"

[tables.book.fields.summary]
multiline = true
max_length = 4000

[tables.book.fields.revision]
mode = "read-only"

# --- genre ----------------------------------------------------------------
# No label: the default is the `name` column. Delete is off by default.
[tables.genre]
display_name = "Genres"
object_name = "genre"

[tables.genre.fields.code]
mode = "create-only"
pattern = '[a-z-]+'
max_length = 20

# --- publisher ------------------------------------------------------------
# A lookup table: books can pick a publisher, but nothing here changes. It is
# not listed on its own.
[tables.publisher]
display_name = "Publishers"
object_name = "publisher"
mode = "pickable"                          # not listed; picked from, linked to, opened read-only

# --- member ---------------------------------------------------------------
[tables.member]
object_name = "member"
allow_delete = true

[tables.member.fields.name]
min_length = 1

[tables.member.fields.email]
pattern = '[^@ \t\r\n]+@[^@ \t\r\n]+'
max_length = 254

# --- loan -----------------------------------------------------------------
[tables.loan]
object_name = "loan"
allow_delete = true

[tables.loan.fields.book_id]
display_name = "Book"

[tables.loan.fields.member_id]
display_name = "Member"

[tables.loan.fields.loan_period]
type = "duration"
unit = "seconds"
min = "1d"
max = "90d"
display_name = "Loan period"

[tables.loan.fields.returned]
type = "bool"                              # an INTEGER column holding 0 or 1

# --- audit_log ------------------------------------------------------------
[tables.audit_log]
mode = "hidden"

# --- many-to-many ---------------------------------------------------------
# book_genre is detected as many-to-many without any entry; this one only names
# the checklist headings (keyed by the table each checklist appears on). It has
# no columns besides its two keys, so it is not listed as a table.
[many_to_many.book_genre]
headings = { book = "Genres", genre = "Books" }

# contribution has extra columns, so it must be declared. Its other columns
# (role, position) are the link fields, configured like any field. Because its
# rows carry data of their own, it is also listed as a read-only table, where
# each row links to its book and its author; `mode = "hidden"` under
# [tables.contribution] would leave it out of the list.
[many_to_many.contribution]
headings = { book = "Contributors", author = "Contributions" }

[tables.contribution.fields.book_id]
display_name = "Book"

[tables.contribution.fields.author_id]
display_name = "Author"

[tables.contribution.fields.role]
tooltip = "What this person did for the book"
allowed = [
  { value = "editor", label = "Editor" },
  { value = "translator", label = "Translator" },
  { value = "illustrator", label = "Illustrator" },
]

[tables.contribution.fields.position]
min = 1
max = 99
"#;

/// The `validate` vectors: a JSON array of cases, one case per line. Each has
/// a `name`, a `rule`, an `input`, the expected `ok` value (or null), the
/// expected `issues` and optionally the expected `limits`.
pub const VALIDATION_CASES: &str = r#"[
  {"name":"null nullable","rule":{"kind":"integer","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":{"type":"null"},"issues":[]},
  {"name":"null required","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":null,"issues":["required"]},
  {"name":"null required text","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":null,"issues":["required"]},
  {"name":"blob rejects input","rule":{"kind":"blob","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"x"},"ok":null,"issues":["wrongType"]},
  {"name":"any rejects input","rule":{"kind":"any","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"x"},"ok":null,"issues":["wrongType"]},
  {"name":"blob null nullable","rule":{"kind":"blob","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":{"type":"null"},"issues":[]},
  {"name":"integer got text","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"1"},"ok":null,"issues":["wrongType"]},
  {"name":"text got integer","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"1"},"ok":null,"issues":["wrongType"]},
  {"name":"real got integer","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"1"},"ok":null,"issues":["wrongType"]},
  {"name":"duration got text","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"1s"},"ok":null,"issues":["wrongType"]},
  {"name":"bool got text","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"1"},"ok":null,"issues":["wrongType"]},
  {"name":"integer plain","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"42"},"ok":{"type":"integer","value":"42"},"issues":[]},
  {"name":"integer plus","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"+7"},"ok":{"type":"integer","value":"7"},"issues":[]},
  {"name":"integer leading zeros","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"007"},"ok":{"type":"integer","value":"7"},"issues":[]},
  {"name":"integer minus zero","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-0"},"ok":{"type":"integer","value":"0"},"issues":[]},
  {"name":"integer negative","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-15"},"ok":{"type":"integer","value":"-15"},"issues":[]},
  {"name":"integer max i64","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"9223372036854775807"},"ok":{"type":"integer","value":"9223372036854775807"},"issues":[]},
  {"name":"integer min i64","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-9223372036854775808"},"ok":{"type":"integer","value":"-9223372036854775808"},"issues":[]},
  {"name":"integer past i64","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"9223372036854775808"},"ok":null,"issues":["notInteger"]},
  {"name":"integer empty","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":""},"ok":null,"issues":["notInteger"]},
  {"name":"integer sign only","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"+"},"ok":null,"issues":["notInteger"]},
  {"name":"integer decimal","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"1.5"},"ok":null,"issues":["notInteger"]},
  {"name":"integer spaces","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":" 1"},"ok":null,"issues":["notInteger"]},
  {"name":"integer trailing space","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"1 "},"ok":null,"issues":["notInteger"]},
  {"name":"integer letters","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"12a"},"ok":null,"issues":["notInteger"]},
  {"name":"integer double sign","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"+-1"},"ok":null,"issues":["notInteger"]},
  {"name":"integer hex","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"0x10"},"ok":null,"issues":["notInteger"]},
  {"name":"integer below min","rule":{"kind":"integer","nullable":false,"unit":null,"min":"0","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-1"},"ok":null,"issues":["belowMin"],"limits":["0"]},
  {"name":"integer at min","rule":{"kind":"integer","nullable":false,"unit":null,"min":"0","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"0"},"ok":{"type":"integer","value":"0"},"issues":[]},
  {"name":"integer above max","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":"100","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"101"},"ok":null,"issues":["aboveMax"],"limits":["100"]},
  {"name":"integer at max","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":"100","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"100"},"ok":{"type":"integer","value":"100"},"issues":[]},
  {"name":"integer in range","rule":{"kind":"integer","nullable":false,"unit":null,"min":"1","max":"10","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"5"},"ok":{"type":"integer","value":"5"},"issues":[]},
  {"name":"integer compared numerically","rule":{"kind":"integer","nullable":false,"unit":null,"min":"9","max":"10","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"011"},"ok":null,"issues":["aboveMax"],"limits":["10"]},
  {"name":"integer allowed hit","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":[{"value":{"type":"integer","value":"1"},"label":"One"},{"value":{"type":"integer","value":"2"},"label":"Two"}],"emptyIsNull":false},"input":{"type":"integer","value":"+2"},"ok":{"type":"integer","value":"2"},"issues":[]},
  {"name":"integer allowed miss","rule":{"kind":"integer","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":[{"value":{"type":"integer","value":"1"},"label":"One"}],"emptyIsNull":false},"input":{"type":"integer","value":"3"},"ok":null,"issues":["notAllowed"]},
  {"name":"integer min and allowed","rule":{"kind":"integer","nullable":false,"unit":null,"min":"5","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":[{"value":{"type":"integer","value":"1"},"label":"One"}],"emptyIsNull":false},"input":{"type":"integer","value":"3"},"ok":null,"issues":["belowMin","notAllowed"],"limits":["5",null]},
  {"name":"integer min and max inverted","rule":{"kind":"integer","nullable":false,"unit":null,"min":"5","max":"3","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"4"},"ok":null,"issues":["belowMin","aboveMax"],"limits":["5","3"]},
  {"name":"real plain","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1.5"},"ok":{"type":"real","value":"1.5"},"issues":[]},
  {"name":"real integer form","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"3"},"ok":{"type":"real","value":"3"},"issues":[]},
  {"name":"real leading dot","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":".5"},"ok":{"type":"real","value":".5"},"issues":[]},
  {"name":"real trailing dot","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"5."},"ok":{"type":"real","value":"5."},"issues":[]},
  {"name":"real exponent","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1e3"},"ok":{"type":"real","value":"1e3"},"issues":[]},
  {"name":"real signed exponent","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"-2.5E-3"},"ok":{"type":"real","value":"-2.5E-3"},"issues":[]},
  {"name":"real plus sign kept","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"+1.0"},"ok":{"type":"real","value":"+1.0"},"issues":[]},
  {"name":"real overflow","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1e400"},"ok":null,"issues":["notReal"]},
  {"name":"real dot only","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"."},"ok":null,"issues":["notReal"]},
  {"name":"real empty","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":""},"ok":null,"issues":["notReal"]},
  {"name":"real inf","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"inf"},"ok":null,"issues":["notReal"]},
  {"name":"real nan","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"NaN"},"ok":null,"issues":["notReal"]},
  {"name":"real bare exponent","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"e5"},"ok":null,"issues":["notReal"]},
  {"name":"real dangling exponent","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1e"},"ok":null,"issues":["notReal"]},
  {"name":"real spaces","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":" 1.5"},"ok":null,"issues":["notReal"]},
  {"name":"real comma","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1,5"},"ok":null,"issues":["notReal"]},
  {"name":"real two dots","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"1.2.3"},"ok":null,"issues":["notReal"]},
  {"name":"real below min","rule":{"kind":"real","nullable":false,"unit":null,"min":"0.5","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"0.25"},"ok":null,"issues":["belowMin"],"limits":["0.5"]},
  {"name":"real above max","rule":{"kind":"real","nullable":false,"unit":null,"min":null,"max":"1e2","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":"100.5"},"ok":null,"issues":["aboveMax"],"limits":["1e2"]},
  {"name":"real in range","rule":{"kind":"real","nullable":false,"unit":null,"min":"0","max":"1","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"real","value":".5"},"ok":{"type":"real","value":".5"},"issues":[]},
  {"name":"real null nullable","rule":{"kind":"real","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":{"type":"null"},"issues":[]},
  {"name":"bool zero","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"0"},"ok":{"type":"integer","value":"0"},"issues":[]},
  {"name":"bool one","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"1"},"ok":{"type":"integer","value":"1"},"issues":[]},
  {"name":"bool two","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"2"},"ok":null,"issues":["notBool"]},
  {"name":"bool minus one","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-1"},"ok":null,"issues":["notBool"]},
  {"name":"bool plus one","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"+1"},"ok":{"type":"integer","value":"1"},"issues":[]},
  {"name":"bool leading zeros","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"01"},"ok":{"type":"integer","value":"1"},"issues":[]},
  {"name":"bool minus zero","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"-0"},"ok":{"type":"integer","value":"0"},"issues":[]},
  {"name":"bool not a number","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"integer","value":"yes"},"ok":null,"issues":["notBool"]},
  {"name":"bool null not nullable","rule":{"kind":"bool","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":null,"issues":["required"]},
  {"name":"bool null nullable","rule":{"kind":"bool","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":{"type":"null"},"issues":[]},
  {"name":"text plain","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abc"},"ok":{"type":"text","value":"abc"},"issues":[]},
  {"name":"text empty ok","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":""},"ok":{"type":"text","value":""},"issues":[]},
  {"name":"text not trimmed","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"  a "},"ok":{"type":"text","value":"  a "},"issues":[]},
  {"name":"empty is null nullable","rule":{"kind":"text","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":true},"input":{"type":"text","value":""},"ok":{"type":"null"},"issues":[]},
  {"name":"empty is null not nullable","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":true},"input":{"type":"text","value":""},"ok":{"type":"text","value":""},"issues":[]},
  {"name":"empty not null when flag off","rule":{"kind":"text","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":""},"ok":{"type":"text","value":""},"issues":[]},
  {"name":"empty is null non-empty kept","rule":{"kind":"text","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":true},"input":{"type":"text","value":"a"},"ok":{"type":"text","value":"a"},"issues":[]},
  {"name":"empty is null space kept","rule":{"kind":"text","nullable":true,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":true},"input":{"type":"text","value":" "},"ok":{"type":"text","value":" "},"issues":[]},
  {"name":"empty is null still checks length","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":1,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":true},"input":{"type":"text","value":""},"ok":null,"issues":["tooShort"],"limits":["1"]},
  {"name":"too short","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":3,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"ab"},"ok":null,"issues":["tooShort"],"limits":["3"]},
  {"name":"exactly min length","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":3,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abc"},"ok":{"type":"text","value":"abc"},"issues":[]},
  {"name":"too long","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":3,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abcd"},"ok":null,"issues":["tooLong"],"limits":["3"]},
  {"name":"exactly max length","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":3,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abc"},"ok":{"type":"text","value":"abc"},"issues":[]},
  {"name":"length counts e acute once","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":1,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"\u00e9"},"ok":{"type":"text","value":"\u00e9"},"issues":[]},
  {"name":"length counts emoji once","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":1,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"\ud83d\ude00"},"ok":{"type":"text","value":"\ud83d\ude00"},"issues":[]},
  {"name":"length counts combining as two","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":1,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"e\u0301"},"ok":null,"issues":["tooLong"],"limits":["1"]},
  {"name":"combining sequence two chars ok","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":2,"maxLength":2,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"e\u0301"},"ok":{"type":"text","value":"e\u0301"},"issues":[]},
  {"name":"emoji too short","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":2,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"\ud83d\ude00"},"ok":null,"issues":["tooShort"],"limits":["2"]},
  {"name":"pattern full match","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[a-c]+","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abc"},"ok":{"type":"text","value":"abc"},"issues":[]},
  {"name":"pattern anchored: prefix only","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"ab"},"ok":null,"issues":["patternMismatch"],"limits":["a"]},
  {"name":"pattern anchored: suffix only","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"ab"},"ok":null,"issues":["patternMismatch"],"limits":["b"]},
  {"name":"pattern alternation anchored","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a|b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"ab"},"ok":null,"issues":["patternMismatch"],"limits":["a|b"]},
  {"name":"pattern alternation hit","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a|b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"b"},"ok":{"type":"text","value":"b"},"issues":[]},
  {"name":"pattern digits","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[0-9]{3}-[0-9]{4}","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"555-1234"},"ok":{"type":"text","value":"555-1234"},"issues":[]},
  {"name":"pattern digits miss","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[0-9]{3}-[0-9]{4}","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"5551234"},"ok":null,"issues":["patternMismatch"],"limits":["[0-9]{3}-[0-9]{4}"]},
  {"name":"text allowed hit","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":[{"value":{"type":"text","value":"red"},"label":"Red"},{"value":{"type":"text","value":"blue"},"label":"Blue"}],"emptyIsNull":false},"input":{"type":"text","value":"blue"},"ok":{"type":"text","value":"blue"},"issues":[]},
  {"name":"text allowed miss","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":[{"value":{"type":"text","value":"red"},"label":"Red"}],"emptyIsNull":false},"input":{"type":"text","value":"Red"},"ok":null,"issues":["notAllowed"]},
  {"name":"text issue order","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":5,"maxLength":null,"pattern":"[0-9]+","allowed":[{"value":{"type":"text","value":"12345"},"label":"x"}],"emptyIsNull":false},"input":{"type":"text","value":"ab"},"ok":null,"issues":["tooShort","patternMismatch","notAllowed"],"limits":["5","[0-9]+",null]},
  {"name":"text too long and mismatch","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":2,"pattern":"[0-9]+","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"abc"},"ok":null,"issues":["tooLong","patternMismatch"],"limits":["2","[0-9]+"]},
  {"name":"duration bare integer seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"90"},"ok":{"type":"duration","value":"1m30s"},"issues":[]},
  {"name":"duration bare integer ms","rule":{"kind":"duration","nullable":false,"unit":"milliseconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1500"},"ok":{"type":"duration","value":"1s500ms"},"issues":[]},
  {"name":"duration bare integer minutes","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"90"},"ok":{"type":"duration","value":"1h30m"},"issues":[]},
  {"name":"duration bare integer hours","rule":{"kind":"duration","nullable":false,"unit":"hours","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"48"},"ok":{"type":"duration","value":"2d"},"issues":[]},
  {"name":"duration bare integer days","rule":{"kind":"duration","nullable":false,"unit":"days","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"3"},"ok":{"type":"duration","value":"3d"},"issues":[]},
  {"name":"duration 1h30m seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h30m"},"ok":{"type":"duration","value":"1h30m"},"issues":[]},
  {"name":"duration 1h 30m seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h 30m"},"ok":{"type":"duration","value":"1h30m"},"issues":[]},
  {"name":"duration days from hours","rule":{"kind":"duration","nullable":false,"unit":"hours","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"2d"},"ok":{"type":"duration","value":"2d"},"issues":[]},
  {"name":"duration 24h is a day","rule":{"kind":"duration","nullable":false,"unit":"hours","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"24h"},"ok":{"type":"duration","value":"1d"},"issues":[]},
  {"name":"duration ms unit ms","rule":{"kind":"duration","nullable":false,"unit":"milliseconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1s 5ms"},"ok":{"type":"duration","value":"1s5ms"},"issues":[]},
  {"name":"duration zero seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"0"},"ok":{"type":"duration","value":"0s"},"issues":[]},
  {"name":"duration zero minutes","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"0s"},"ok":{"type":"duration","value":"0m"},"issues":[]},
  {"name":"duration zero days","rule":{"kind":"duration","nullable":false,"unit":"days","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"0d"},"ok":{"type":"duration","value":"0d"},"issues":[]},
  {"name":"duration zero ms","rule":{"kind":"duration","nullable":false,"unit":"milliseconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"0"},"ok":{"type":"duration","value":"0ms"},"issues":[]},
  {"name":"duration minus zero","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-0"},"ok":{"type":"duration","value":"0s"},"issues":[]},
  {"name":"duration negative bare","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-90"},"ok":{"type":"duration","value":"-1m30s"},"issues":[]},
  {"name":"duration negative components","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-1h30m"},"ok":{"type":"duration","value":"-1h30m"},"issues":[]},
  {"name":"duration minutes unit canonical","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"120m"},"ok":{"type":"duration","value":"2h"},"issues":[]},
  {"name":"duration 2000ms in seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"2000ms"},"ok":{"type":"duration","value":"2s"},"issues":[]},
  {"name":"duration 1500ms in seconds","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1500ms"},"ok":null,"issues":["durationPrecision"],"limits":["seconds"]},
  {"name":"duration 90s in minutes","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"90s"},"ok":null,"issues":["durationPrecision"],"limits":["minutes"]},
  {"name":"duration 1h in days","rule":{"kind":"duration","nullable":false,"unit":"days","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h"},"ok":null,"issues":["durationPrecision"],"limits":["days"]},
  {"name":"duration 1s in ms","rule":{"kind":"duration","nullable":false,"unit":"milliseconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1s"},"ok":{"type":"duration","value":"1s"},"issues":[]},
  {"name":"duration out of order","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"30m1h"},"ok":null,"issues":["notDuration"]},
  {"name":"duration repeated suffix","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h1h"},"ok":null,"issues":["notDuration"]},
  {"name":"duration double space","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h  30m"},"ok":null,"issues":["notDuration"]},
  {"name":"duration leading space","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":" 1h"},"ok":null,"issues":["notDuration"]},
  {"name":"duration trailing space","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h "},"ok":null,"issues":["notDuration"]},
  {"name":"duration uppercase suffix","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1H"},"ok":null,"issues":["notDuration"]},
  {"name":"duration decimal","rule":{"kind":"duration","nullable":false,"unit":"hours","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1.5h"},"ok":null,"issues":["notDuration"]},
  {"name":"duration empty","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":""},"ok":null,"issues":["notDuration"]},
  {"name":"duration sign only","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-"},"ok":null,"issues":["notDuration"]},
  {"name":"duration missing suffix after component","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h30"},"ok":null,"issues":["notDuration"]},
  {"name":"duration space before suffix","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1 h"},"ok":null,"issues":["notDuration"]},
  {"name":"duration unknown suffix","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"5w"},"ok":null,"issues":["notDuration"]},
  {"name":"duration double sign","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"--1s"},"ok":null,"issues":["notDuration"]},
  {"name":"duration plus sign","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"+1s"},"ok":null,"issues":["notDuration"]},
  {"name":"duration overflow bare","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"9223372036854775808"},"ok":null,"issues":["notDuration"]},
  {"name":"duration overflow days in ms","rule":{"kind":"duration","nullable":false,"unit":"milliseconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"200000000000d"},"ok":null,"issues":["notDuration"]},
  {"name":"duration huge","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"99999999999999999999999999999999999999999d"},"ok":null,"issues":["notDuration"]},
  {"name":"duration max count","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"9223372036854775807"},"ok":{"type":"duration","value":"106751991167300d15h30m7s"},"issues":[]},
  {"name":"duration below min","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":"30m","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"10m"},"ok":null,"issues":["belowMin"],"limits":["30m"]},
  {"name":"duration at min","rule":{"kind":"duration","nullable":false,"unit":"minutes","min":"30m","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"30m"},"ok":{"type":"duration","value":"30m"},"issues":[]},
  {"name":"duration above max","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":"1h","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"1h1s"},"ok":null,"issues":["aboveMax"],"limits":["1h"]},
  {"name":"duration at max","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":"1h","minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"60m"},"ok":{"type":"duration","value":"1h"},"issues":[]},
  {"name":"duration negative below min","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":"-1m","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-61s"},"ok":null,"issues":["belowMin"],"limits":["-1m"]},
  {"name":"duration bound as bare count","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":"0s","max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"duration","value":"-1"},"ok":null,"issues":["belowMin"],"limits":["0s"]},
  {"name":"duration null not nullable","rule":{"kind":"duration","nullable":false,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":null,"issues":["required"]},
  {"name":"duration null nullable","rule":{"kind":"duration","nullable":true,"unit":"seconds","min":null,"max":null,"minLength":null,"maxLength":null,"pattern":null,"allowed":null,"emptyIsNull":false},"input":{"type":"null"},"ok":{"type":"null"},"issues":[]},
  {"name":"pattern explicit digits reject Arabic-Indic digit","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[0-9]+","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"\u0663"},"ok":null,"issues":["patternMismatch"],"limits":["[0-9]+"]},
  {"name":"pattern explicit digits accept ASCII digit","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[0-9]+","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"3"},"ok":{"type":"text","value":"3"},"issues":[]},
  {"name":"pattern negated explicit space class accepts no-break space","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"[^ \\t\\r\\n]+","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"a\u00a0b"},"ok":{"type":"text","value":"a\u00a0b"},"issues":[]},
  {"name":"pattern explicit blank class rejects ideographic space","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a[ \\t]b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"a\u3000b"},"ok":null,"issues":["patternMismatch"],"limits":["a[ \\t]b"]},
  {"name":"pattern escaped dot matches a dot","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a\\.b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"a.b"},"ok":{"type":"text","value":"a.b"},"issues":[]},
  {"name":"pattern escaped dot rejects another character","rule":{"kind":"text","nullable":false,"unit":null,"min":null,"max":null,"minLength":null,"maxLength":null,"pattern":"a\\.b","allowed":null,"emptyIsNull":false},"input":{"type":"text","value":"axb"},"ok":null,"issues":["patternMismatch"],"limits":["a\\.b"]}
]
"#;
