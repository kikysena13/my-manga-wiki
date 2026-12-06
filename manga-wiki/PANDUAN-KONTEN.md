# Guide to adding characters

## Example: Mayien

Mayien, Queen of the Nameless, has a profile at `content/characters/mayien.md`. Her portrait is stored locally at `static/images/characters/mayien.png`, so the site does not depend on external image links.

While `zola serve` is running, open the **Characters** page and select Mayien. Changes to content files are rebuilt automatically.

## Adding a new character

1. Copy `templates/starter-character.md`.
2. Save the copy in `content/characters/`, for example as `content/characters/character-name.md`.
3. Complete its title, summary, metadata, and Markdown sections.
4. Put the image in `static/images/characters/`, then set `portrait` to its path relative to `static/`, for example `images/characters/character-name.png`.
5. Save the file. Zola will show the new character in the **Characters** index.

## Filling in the information

At the top of the Markdown file, between the two `+++` lines, fill in the TOML front matter:

```toml
title = "Character Name"
description = "A short summary displayed in lists and on the profile page."
template = "character.html"

[taxonomies]
categories = ["Characters"]
tags = ["Main Character"]

[extra]
name = "Character Name"
portrait = "images/characters/character-name.png"
aliases = ["Nickname"]
titles = ["Title"]
age = "18"
gender = "Female"
birthday = "May 12"
height = "165 cm"
species = "Human"
occupation = "Guardian"
affiliation = "Organization Name"
status = "Active"
first_appearance = "Chapter 1"
quote = "Character quote"
article_type = "Character"
```

Remove fields whose information is unknown, or leave their values empty. Empty fields are not displayed in the profile panel. Do not invent story facts that have not been established.

After the closing `+++` line, write the profile in Markdown. Each `#` heading becomes a page section, for example:

```markdown
# Personality
Write the character's personality here.

# Appearance
Write the established physical traits here.

# Background
Write the character's history here.

# Powers and abilities
Write the character's abilities and their limitations here.

# Relationships
Write the character's relationships with other figures here.
```

You may remove sections that are not needed. Use internal links to connect articles, for example `[Example Organization](/organizations/example/)`.

## Frequently used file locations

- Character articles: `content/characters/`
- Character images: `static/images/characters/`
- Template for a new profile: `templates/starter-character.md`
- Character profile panel: `templates/character.html`
- The character index is generated automatically from the articles in the character folder.

Run `zola serve` for a local preview, or `zola build` to ensure the site builds successfully.
