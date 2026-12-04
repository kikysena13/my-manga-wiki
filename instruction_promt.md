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
