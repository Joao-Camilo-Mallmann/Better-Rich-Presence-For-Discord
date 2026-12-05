# open-source-project Specification

## Purpose
Defines what makes the repository ready for community contributions: the MIT license, the README positioning, the contributor guide, and the agent rules that point to them.
## Requirements
### Requirement: MIT license
The repository SHALL include a `LICENSE` file at its root containing the standard MIT license text with the copyright line `Copyright (c) 2026 João Camilo Mallmann`.

#### Scenario: License is discoverable
- **WHEN** a visitor opens the repository root
- **THEN** a `LICENSE` file with the MIT text and the copyright holder is present

### Requirement: README open-source positioning
The repository SHALL have a single README, `README.md`, written in English. It SHALL show an MIT license badge, state the "by coders, for coders" positioning near the top, and include a "Contributing and Open Source" section that links to `CONTRIBUTING.md` and `LICENSE`. The repository SHALL NOT contain language-suffixed copies of the README (such as `README.en.md` or `README.pt.md`).

#### Scenario: Positioning near the top
- **WHEN** a visitor reads the top of `README.md`
- **THEN** the MIT badge and the "by coders, for coders" tagline are visible before the feature table

#### Scenario: Contribution entry point
- **WHEN** a visitor looks for how to contribute from `README.md`
- **THEN** a section links to `CONTRIBUTING.md` and `LICENSE` and names the main contribution paths (add an app, add an icon, fix a bug, propose a feature)

#### Scenario: Single README
- **WHEN** a contributor lists the repository root
- **THEN** `README.md` is the only README file

### Requirement: Contributor guide
The repository SHALL include `CONTRIBUTING.md` that explains how to build and run the app (`bun install`, `bun run tauri dev`), how to add an app to `apps.json`, how to add an icon through `scripts/icon-sources.json` and `npm run assets:generate` (referencing `docs/Icons.md`), the checks to run before opening a pull request, and the OpenSpec workflow for larger changes.

#### Scenario: Add an app
- **WHEN** a contributor wants to add a supported application
- **THEN** `CONTRIBUTING.md` lists the `apps.json` fields and the steps, including the icon steps, to open a pull request

#### Scenario: Larger change
- **WHEN** a contributor plans a feature, behavior fix, or refactor
- **THEN** `CONTRIBUTING.md` tells them to create an OpenSpec change (`/opsx:propose`) with a `tasks.md` before writing code, and names the trivial edits that may skip it

### Requirement: Agent rules reference the contribution docs
`.agents/AGENTS.md` SHALL point to `CONTRIBUTING.md` and `LICENSE` in its documentation references.

#### Scenario: Agent finds the contributor guide
- **WHEN** an agent reads `.agents/AGENTS.md`
- **THEN** it finds links to `CONTRIBUTING.md` and `LICENSE`

### Requirement: README discoverability content
`README.md` SHALL include, as visible text rather than collapsed blocks, a plain-text summary directly after the hero that names the product, "Discord Rich Presence", Windows, and Linux; an "Install" section; a "Guides" section that links to the guides on the website; and an "FAQ" section whose questions are headings. README content SHALL state only facts found in the repository (`public/llms.txt`, `CONTRIBUTING.md`, `docs/*.md`, `apps.json`, or the code) and SHALL NOT compare Better Rich Presence with other products. Every README image SHALL have alt text that describes what the image shows.

#### Scenario: Summary before the feature table
- **WHEN** a visitor or crawler reads the README from the top
- **THEN** a text paragraph that says what the app is and which platforms it supports appears before the feature table

#### Scenario: Install steps
- **WHEN** a visitor wants to install the app
- **THEN** the "Install" section links to the latest release and gives the steps for Windows and for Linux

#### Scenario: Install section matches the release
- **WHEN** the latest release has no Linux package attached
- **THEN** the "Install" section does not claim one is available and points Linux users to building from source

#### Scenario: Guides are linked
- **WHEN** a visitor looks for how-to content
- **THEN** the "Guides" section links to the guides hub and to each guide registered in `public/sitemap.xml`

#### Scenario: Questions are linkable
- **WHEN** a visitor opens the "FAQ" section
- **THEN** each question is a heading with its own anchor and a text answer

### Requirement: GitHub repository metadata
The GitHub repository SHALL have a description that leads with "Discord Rich Presence" and names Windows and Linux, a homepage URL pointing to the landing page, and topics that describe only what the project is: the product, its stack, its platforms, and its audience. Topics unrelated to the project SHALL NOT be set.

#### Scenario: Topics match the project
- **WHEN** a visitor reads the repository topics
- **THEN** they include `discord-rich-presence`, `tauri`, `rust`, `windows`, and `linux`, and none refers to another language, library, or unrelated project

#### Scenario: Description in search results
- **WHEN** the repository appears in a search result
- **THEN** the description says it is a Discord Rich Presence app for Windows and Linux

### Requirement: Issue and pull request templates
The repository SHALL include GitHub issue forms under `.github/ISSUE_TEMPLATE/` for a bug report, an app request, and a feature request, an issue template `config.yml` with contact links, and `.github/PULL_REQUEST_TEMPLATE.md` listing the checks from `CONTRIBUTING.md`.

#### Scenario: Bug report
- **WHEN** a user opens a new bug report
- **THEN** the form asks for the app version, the operating system and (on Linux) the desktop environment, the steps to reproduce, and the expected and actual behavior

#### Scenario: App request
- **WHEN** a user asks for a new supported app
- **THEN** the form asks for the app name and its executable names and links to the "Add an app" steps in `CONTRIBUTING.md`

#### Scenario: Pull request
- **WHEN** a contributor opens a pull request
- **THEN** the description is pre-filled with a summary section and a checklist of the checks to run

