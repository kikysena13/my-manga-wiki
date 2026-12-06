# Mayien Archive

A complete static manga encyclopedia built with Zola, Tera, Sass, local SVG assets, and a lightweight Elasticlunr search index.

## Requirements

- Zola 0.20 or newer

## Run locally

```powershell
cd manga-wiki
zola serve
```

Open `http://127.0.0.1:1111/`.

## Build

```powershell
zola build
```

The deployable output is written to `public/`.

## Adding characters and information

See the [content authoring guide](PANDUAN-KONTEN.md). Mayien, Queen of the Nameless, has a profile at `content/characters/mayien.md`.

## Deployment

Upload the generated `public/` directory to any static host. Set the host URL by changing `base_url` in `config.toml`. No database or application server is required.
