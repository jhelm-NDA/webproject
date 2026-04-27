use tiny_http::{Server, Response, Header};
use serde::{Serialize, Deserialize};
use crate::db;

#[derive(Serialize, Deserialize)]
struct Note {
    text: String,
}

pub fn start_api() {
    // TODO 1: Call db::init_db()

    // TODO 2: Start a tiny_http server on port 8000

    // TODO 3: Loop over incoming requests

        // TODO 4: If method == GET and url == "/notes":
        //   - Call db::get_notes()
        //   - Convert notes to JSON
        //   - Return JSON with Content-Type: application/json

        // TODO 5: If method == POST and url == "/notes":
        //   - Read the request body into a String
        //   - Convert JSON into a Note struct
        //   - Call db::add_note(&note.text)
        //   - Return "OK"

        // TODO 6: Otherwise return 404
}
