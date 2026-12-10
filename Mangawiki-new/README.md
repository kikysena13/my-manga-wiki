# Mayien Archive Full Stack

The Zola project remains in `../manga-wiki`. This directory contains the React, Axum, MySQL, and Rust importer replacement.

## Database migration

Add a private `Mangawiki-new/backend/.env` file based on `.env.example`:

```env
DATABASE_URL=mysql://<user>:<password>@127.0.0.1:3306/mangawiki
```

Create the database in MySQL, then run:

```powershell
cd Mangawiki-new\backend
sqlx migrate run --source ..\database\migrations

cd ..\migration
cargo run
```

To sync a single Markdown file or a whole content folder, pass its path relative to `manga-wiki/content`:

```powershell
cargo run -- --only chapters/chapter-98.md
cargo run -- --only chapters/
```

A full `cargo run` also unpublishes database entries that no longer have a source Markdown file. Targeted imports do not reconcile other entries.

## Run

With MySQL running and `backend/.env` configured, launch both servers together:

```sh
bash start.sh
```

On Windows, double-click `start.bat` to open both servers in separate terminal windows.

Open the frontend at `http://127.0.0.1:5173`. Stop them with Ctrl+C in the shell, or close both server windows on Windows.

The script requires Rust/Cargo, Node.js/npm, and frontend dependencies (`npm install` in `frontend`).

To run either server separately:

```powershell
cd Mangawiki-new\backend
cargo run
```

```powershell
cd Mangawiki-new\frontend
npm run dev
```
