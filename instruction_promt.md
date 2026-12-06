# PROJECT: Original Manga Universe Wiki

Build a complete, premium-quality static manga encyclopedia website using Zola, a Rust-based static site generator.

The website is dedicated to documenting my original manga universe, including characters, lore, locations, organizations, abilities, history, events, and worldbuilding.

## 1. Technology Requirements

- Static site generator: Zola
- Core ecosystem: Rust
- Templating: Tera
- Content format: Markdown
- Styling: Vanilla CSS
- Client-side interactions: Vanilla JavaScript only when necessary
- Search: Zola-generated search index
- Images: Local static assets

STRICT REQUIREMENTS:
- Do not use React.
- Do not use TypeScript.
- Do not use Node.js.
- Do not use npm.
- Do not use any database.
- Do not use a backend server.
- Do not introduce unnecessary frameworks.
- All content must be statically generated.

## 2. Project Architecture

Create a modular Zola project with a clean directory structure.

Organize content into separate sections:

- Characters
- Locations
- Organizations
- Abilities
- Weapons
- Events
- Species
- Story Arcs
- Chapters
- Lore

Each section should have its own index page, individual article pages, metadata, and appropriate templates.

Use reusable Tera templates and partials.

## 3. Homepage

Create a sophisticated manga encyclopedia homepage featuring:

- Universe branding and logo.
- Hero section.
- Prominent search bar.
- Featured characters.
- Recently added articles.
- Featured locations.
- Organizations and factions.
- Important historical events.
- Browse-by-category navigation.
- Random article functionality.
- Recently updated content.

The homepage should feel like a professional editorial encyclopedia.

## 4. Character Wiki

Each character should have a detailed dedicated profile.

Support the following metadata:

- Character name.
- Japanese name.
- Aliases.
- Titles.
- Portrait.
- Cover illustration.
- Age.
- Gender.
- Birthday.
- Height.
- Weight.
- Species.
- Occupation.
- Affiliation.
- Status.
- First appearance.
- Personality.
- Appearance.
- Biography.
- Background.
- Powers.
- Abilities.
- Skills.
- Weapons.
- Weaknesses.
- Relationships.
- Trivia.
- Quotes.

Create a professional character information panel similar to a manga databook.

Use configurable optional fields so missing information does not create empty sections.

Allow custom Markdown sections for additional character information.

## 5. Wiki Article System

Every article must support:

- Title.
- Summary.
- Cover image.
- Article type.
- Categories.
- Tags.
- Main content.
- Custom sections.
- Related articles.
- References.
- Spoiler warnings.
- Table of contents.
- Breadcrumb navigation.

Use Markdown front matter to define article metadata.

Create reusable layouts for different article types.

## 6. Content Relationships

Implement interconnected wiki articles using internal links.

Examples:

- Character links to affiliated organizations.
- Characters link to other characters.
- Abilities link to their users.
- Locations link to historical events.
- Organizations link to members.
- Events link to participating characters.

Create automatic related-article sections based on metadata or explicit references.

All internal links must work correctly.

## 7. Search

Implement Zola's generated search index.

Features:

- Search characters.
- Search article titles.
- Search descriptions.
- Search lore.
- Search aliases.
- Search results with article thumbnails.
- Keyboard-friendly navigation.
- Instant suggestions.
- Empty state and no-result handling.

Use a lightweight JavaScript search implementation without introducing a frontend framework.

## 8. Visual Design

Create a premium manga encyclopedia design.

Design direction:

- Minimalist editorial interface.
- Elegant typography.
- Dark mode and light mode.
- High-quality image presentation.
- Manga-inspired atmosphere.
- Restrained accent colors.
- Subtle transitions.
- Excellent whitespace.
- Responsive layouts.
- Professional article layouts.
- Beautiful character galleries.

Avoid excessive gradients, excessive rounded cards, generic SaaS aesthetics, and unnecessary animations.

The website should look like an established manga encyclopedia, not a generic template.

## 9. Image Management

Use local images stored in:

static/images/characters/
static/images/locations/
static/images/organizations/
static/images/abilities/
static/images/manga/

Support:

- Character portraits.
- Hero images.
- Image galleries.
- Captions.
- Alt text.
- Image thumbnails.
- Responsive image layouts.

Do not require an external image hosting service.

## 10. Navigation

Implement:

- Main navigation.
- Category dropdowns.
- Breadcrumbs.
- Sidebar table of contents.
- Related article navigation.
- Previous and next article links.
- Alphabetical character index.
- Category listing pages.
- Tag listing pages.

## 11. Spoiler System

Implement spoiler warning components.

Allow selected article sections to be hidden behind a spoiler disclosure.

Provide spoiler warnings for major story revelations and chapter-specific content.

Use native HTML disclosure elements where appropriate.

## 12. Content Authoring

Make adding new content extremely easy.

A new character should only require creating a Markdown file with front matter and content.

Create reusable starter templates for:

- Character.
- Location.
- Organization.
- Ability.
- Event.
- Lore.
- Weapon.
- Story arc.

Provide example content and documentation.

## 13. Performance and Accessibility

- Generate static HTML.
- Minimize JavaScript.
- Optimize image loading.
- Support lazy-loaded galleries.
- Use semantic HTML.
- Ensure keyboard navigation.
- Support reduced motion.
- Provide accessible color contrast.
- Avoid layout shifts.
- Make the website fast on low-end devices.

## 14. Deliverables

Build the complete working website.

Include:

- Zola configuration.
- Base Tera template.
- Reusable components and partials.
- Homepage.
- Character listing page.
- Character detail template.
- Category pages.
- Article templates.
- Search page.
- Dark/light mode.
- Responsive CSS.
- Search implementation.
- Sample manga content.
- Example character profiles.
- README documentation.
- Deployment instructions.

Ensure the project builds successfully using:

zola build

And runs locally using:

zola serve

Do not merely generate mockups or static screenshots.

Implement a fully navigable, functional static wiki website.

Prioritize excellent visual design, content organization, extensibility, and maintainability.

folder structure:

manga-wiki/
├── config.toml
├── content/
│   ├── _index.md
│   ├── characters/
│   │   ├── _index.md
│   │   └── kael.md
│   ├── locations/
│   ├── organizations/
│   ├── abilities/
│   ├── events/
│   └── lore/
├── static/
│   ├── css/
│   ├── js/
│   └── images/
│       ├── characters/
│       ├── locations/
│       └── manga/
├── templates/
│   ├── base.html
│   ├── index.html
│   ├── section.html
│   ├── page.html
│   ├── character.html
│   └── partials/
└── sass/

---

# PHASE 2: Full-stack React + Rust Axum + MySQL Migration

The original Zola static site has already been created in `manga-wiki/`.

Build the complete full-stack replacement inside `Mangawiki-new/`.

## Goal

Replace Zola runtime behavior with:

- Frontend: React + TypeScript + Vite
- Backend: Rust + Axum
- Database: MySQL via SQLx
- Content migration: Rust importer from the existing Zola Markdown files
- Assets: local files only; preserve existing images

Do not modify or delete `manga-wiki/`. It is the source/reference project.

The result must preserve the existing Mayien Archive visual direction, article content, navigation, images, categories, tags, spoiler handling, related articles, dark mode, responsive layout, and search experience.

## Existing target structure

Use and complete this structure:

```text
Mangawiki-new/
├── frontend/
├── backend/
├── database/
│   └── migrations/
├── migration/
└── static-assets/
```

## Backend requirements

Implement the API in `Mangawiki-new/backend`.

Use Axum, Tokio, SQLx, MySQL, Serde, Tower HTTP CORS, tracing, and dotenvy.

Read `DATABASE_URL` from `backend/.env`.

Implement:

```text
GET /health
GET /api/articles
GET /api/articles/:slug
GET /api/articles/random
GET /api/articles?type=character
GET /api/articles?category=:categorySlug
GET /api/articles?tag=:tagSlug
GET /api/search?q=:query
GET /api/categories
GET /api/tags
```

API behavior:

- Return JSON with consistent typed response structures.
- Only return published articles.
- Support pagination on listing and search endpoints.
- Search title, description, aliases/metadata, and Markdown content.
- Return article categories, tags, relations, and metadata in article detail responses.
- Use appropriate HTTP status codes and JSON error responses.
- Enable CORS for the local Vite development URL.
- Add clear module separation, for example:

```text
src/
├── main.rs
├── app.rs
├── config.rs
├── db.rs
├── error.rs
├── models/
├── routes/
└── services/
```

Do not place the whole application in one Rust file.

## MySQL schema requirements

Use and improve the existing migration in `Mangawiki-new/database/migrations/`.

Keep the existing core tables:

- `articles`
- `categories`
- `tags`
- `article_categories`
- `article_tags`
- `article_relations`
- `media`

Requirements:

- Preserve UTF-8 support using `utf8mb4`.
- Use UUID strings for article and media IDs.
- Store arbitrary old Zola `extra` frontmatter in `articles.metadata` JSON.
- Ensure lookup indexes exist for slug, article type, publish status, category/tag relations, and search.
- Include both `.up.sql` and `.down.sql` migrations.
- Do not apply destructive migrations automatically.

## Markdown importer requirements

Implement a functional Rust importer in `Mangawiki-new/migration`.

It must read all Markdown article files from `manga-wiki/content/` and ignore section index files named `_index.md`.

Parse Zola TOML frontmatter delimited by `+++`.

For each Markdown page:

- Infer the article type from the parent content directory.
- Generate the canonical slug, for example `characters/sizuki`, `locations/hollow-meridian`, and `events/the-twin-stars`.
- Import title, description, main Markdown body, `article_type`, cover/portrait path, spoiler, categories, tags, related articles, and all `extra` fields.
- Store unused or variable `extra` properties in `metadata`.
- Upsert data safely, so rerunning the importer does not create duplicates.
- Import tags and categories plus their junction-table relations.
- Import explicit related article links where they point to existing articles.
- Print a summary: imported, updated, skipped, and failed.
- Fail with readable errors if `DATABASE_URL` is missing or the source directory cannot be found.

Document this usage:

```powershell
cd Mangawiki-new\backend
sqlx migrate run --source ..\database\migrations

cd ..\migration
cargo run
```

## Frontend requirements

Implement the website in `Mangawiki-new/frontend`.

Use React Router, React Query, Axios, React Markdown, and Remark GFM, which are already installed.

Replace the starter Vite screen entirely.

Create a reusable structure, for example:

```text
src/
├── api/
├── components/
│   ├── layout/
│   ├── article/
│   ├── search/
│   └── ui/
├── pages/
├── hooks/
├── types/
├── App.tsx
└── main.tsx
```

Required routes:

```text
/                         Homepage
/articles/:slug           Article detail
/characters               Character listing
/locations                Location listing
/organizations            Organization listing
/abilities                Ability listing
/events                   Event listing
/lore                     Lore listing
/weapons                  Weapon listing
/species                  Species listing
/story-arcs               Story arc listing
/chapters                 Chapter listing
/search                   Search page
/categories/:slug         Category listing
/tags/:slug               Tag listing
```

Required UI:

- Header with responsive navigation.
- Search form and search-results page.
- Theme switcher with persisted light/dark choice in `localStorage`.
- Homepage with featured/recent content drawn from the API.
- Article detail with breadcrumbs, article type, title and description, table of contents generated from Markdown headings, spoiler disclosure, Markdown body, image/portrait infobox, metadata panel, categories and tags, and related articles.
- Responsive article listing cards.
- Empty, loading, and API-error states.
- Random article button using `/api/articles/random`.
- Accessible semantic HTML, visible focus states, and keyboard-friendly controls.
- Preserve the existing editorial manga encyclopedia appearance. Reuse and adapt the old Zola CSS design from `manga-wiki/sass/style.scss`; do not retain Vite branding or generic starter styles.

Assets should load from `frontend/public/images/` using paths such as `/images/characters/mayien.png`.

## Development configuration

Add frontend `.env.example`:

```env
VITE_API_BASE_URL=http://127.0.0.1:3000
```

Configure Vite proxying or Axios base URL so the frontend can use the backend locally.

Add safe ignore files so these are never committed:

```gitignore
backend/.env
frontend/.env
frontend/node_modules/
frontend/dist/
backend/target/
migration/target/
```

Do not expose database credentials in source code, logs, frontend code, or documentation examples.

## Verification

Before declaring the work complete, run and fix all issues from:

```powershell
cd Mangawiki-new\frontend
npm run build

cd ..\backend
cargo fmt --check
cargo check

cd ..\migration
cargo fmt --check
cargo check
```

If MySQL is reachable, also run:

```powershell
cd Mangawiki-new\backend
sqlx migrate info --source ..\database\migrations
```

Report clearly if database connection cannot be tested due to local MySQL, firewall, or credential configuration.

Do not leave placeholder `Hello, world!`, Vite branding, mock-only article data, or unfinished TODO screens. Build usable production-quality source code.
