//! The sample library database and its config, written out in full so the
//! fixtures and the tests read no file from the repository.

/// An example library database: run on an empty SQLite database.
pub(super) const SCHEMA: &str = r"-- Example library database for the Database Manager. Run on an empty SQLite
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
pub(super) const EXAMPLE_CONFIG: &str = r#"# Database Manager config for the library database in schema.sql.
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
