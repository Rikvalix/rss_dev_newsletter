# Project context — rss_dev_newsletter

## What this project is

The RSS Dev Newsletter project is a web application designed to provide developers with a curated selection of articles and news related to the world of software development.
The project aims to keep developers informed about the latest trends, technologies, and best practices in the industry.

## Business rules / invariants

- One Classification and one Summary per day maximum (`DailyGuard`).
- A Summary is never generated without a Classification for the same day.
- FeedItems are deduplicated by GUID within a Feed.
- A FeedItem title must not be empty; a GUID is auto-generated (SHA-256) when the RSS item has none or when the GUID is a URL.
- A Feed URL must start with `http://` or `https://`.
- Inactive Feeds are never fetched.

## Ubiquitous Language (glossary)

| Term | Definition | Code location |
|---|---|---|
| Feed | A configured RSS source (e.g. TLDR AI). Has a type, URL, active flag. | `domain/rss/model.rs::Feed` |
| FeedItem | A single article ingested from a Feed. Identified by a GUID. | `domain/rss/model.rs::FeedItem` |
| FeedType | Category of a Feed: Tech, Data, DevOps, Ai. | `domain/rss/model.rs::Type` |
| Classification | AI selection of the most important FeedItems of the day. | `domain/ai/model.rs::AiClassification` |
| Summary | AI-generated global summary built from a Classification. | `domain/ai/model.rs::AiSummary` |
| Newsletter | The final published markdown content, exposed via the web API. | `domain/summary/model.rs::Summary` |
| Notification | A delivery target (e.g. Discord webhook) for the daily Newsletter. | `domain/notification/model.rs::Notification` |

## Domain Driven Design

The project follows Domain Driven Design principles to ensure a clear separation between the domain logic and the infrastructure code.

### Bounded Contexts

| Context | Responsibility | Module |
|---|---|---|
| RSS Ingestion | Fetch, parse, deduplicate and store Feeds/FeedItems | `domain/rss/` |
| AI Curation | Classify important articles, generate summaries via Mistral | `domain/ai/` |
| Publication | Compose the Newsletter markdown, store it, notify targets | `domain/summary/`, `domain/notification/` |
| Web Interface | Read-only API to browse published Newsletters | `domain/web/` |

### Layer dependency rules (enforced)

```
domain/      → depends on NOTHING outside itself (no sqlx, no infrastructure, no application)
ports/       → depends only on domain/ (contracts for repositories, AI, notifications)
application/ → depends on domain/ and ports/ (services, processors, scheduler)
infrastructure/ → depends on domain/, ports/, application/ (adapters, repositories, web)
```

Forbidden:
- `use crate::infrastructure` inside `src/domain/` or `src/ports/`
- `use crate::application` inside `src/domain/`
- `sqlx::FromRow` or any ORM annotation inside `src/domain/`

### Patterns in use

- **Value Objects**: `FeedId`, `FeedItemId`, `Guid`, `FeedUrl` (`domain/rss/value_objects.rs`)
- **Domain Services**: `DailyGuard`, `ImportantArticlesSelector` (`domain/ai/services/`), `NewsletterComposer` (`domain/summary/services/`)
- **Repository ports**: traits in `ports/repository_i.rs`, Postgres impls in `infrastructure/database/repository/`
- **Application Services**: `application/services/*` orchestrate use cases; `application/process/*` are thin cron wrappers that declare the date and delegate
- **Domain errors**: `FeedError`, `FeedItemError` (`domain/rss/errors.rs`), `AiError` (`domain/ai/errors.rs`)


## Stack & constraints

- Language: Rust (edition 2024)
- Database: PostgreSQL (sqlx, migrations in `src/infrastructure/database/migrations/`)
- Web server: Axum
- AI: Mistral API via `reqwest`
- Scheduler: `tokio-cron-scheduler`
- Async runtime: tokio

## Project architecture

```
src/
  domain/           ← pure domain model (entities, value objects, domain services, errors)
  ports/            ← interfaces (repository traits, AI port, notification port)
  application/        ← application services, cron processors, scheduler, config
  infrastructure/   ← Postgres repos, HTTP clients, web handlers, mappers
  config.rs         ← TOML + env configuration
  main.rs           ← composition root
```

Cargo `test`, `fmt` and `clippy` should be run regularly to ensure code quality and BEFORE EVERY COMMIT.

## Useful commands

```
cargo run : run the project with dev config
cargo build : build the project, use --release for production
cargo fmt : format the code
cargo clippy : run the linter, use --fix to apply suggestions
cargo test : run the tests
```
