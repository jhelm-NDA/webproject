use rusqlite::{Connection, params};

// TODO 1: Create a function init_db() that:
//   - Opens notes.db
//   - Creates a table "notes" with columns id (INTEGER PRIMARY KEY) and text (TEXT)

// TODO 2: Create a function add_note(text: &str) that:
//   - Opens notes.db
//   - Inserts a new row into the notes table

// TODO 3: Create a function get_notes() -> Vec<String> that:
//   - Opens notes.db
//   - Selects all note text values
//   - Returns them as a Vec<String>
