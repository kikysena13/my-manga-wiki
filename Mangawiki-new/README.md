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

## Run

```powershell
cd Mangawiki-new\backend
cargo run
```

```powershell
cd Mangawiki-new\frontend
npm run dev
```
