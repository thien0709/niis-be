<div align="center">

# `niis-be`

**High-performance RESTful Backend API for the [niis.is-a.dev](https://niis.is-a.dev) Technical Blogging Platform**

[![Rust](https://img.shields.io/badge/Rust-Edition%202024-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.8-blueviolet?style=flat-square)](https://github.com/tokio-rs/axum)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-15+-336791?style=flat-square&logo=postgresql&logoColor=white)](https://www.postgresql.org/)
[![SQLx](https://img.shields.io/badge/SQLx-Compile--Time%20Checked-2E8B57?style=flat-square)](https://github.com/launchbadge/sqlx)
[![CI](https://github.com/thien0709/niis-be/actions/workflows/sql-check.yml/badge.svg)](https://github.com/thien0709/niis-be/actions/workflows/sql-check.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE)

</div>

---

## Overview

`niis-be` is a production-oriented backend service built with **Rust**, **Axum**, and **PostgreSQL (SQLx)**. It powers the `niis` technical blog platform, providing JWT authentication, role-based access control (RBAC), Markdown article lifecycle management (drafts & published posts), likes, bookmarks, Reddit-style nested comment threads with image attachments, category management, and public author profiles.

The codebase follows a **Feature-Based Layered Architecture** (Handler → Service → Repository Trait → PostgreSQL Implementation), compile-time SQL verification via SQLx, unified API response/error envelopes, structured HTTP tracing, and graceful shutdown.

---

## Table of Contents

- [Key Features](#key-features)
- [Architecture](#architecture)
- [Project Structure](#project-structure)
- [Tech Stack](#tech-stack)
- [Getting Started](#getting-started)
- [Environment Variables](#environment-variables)
- [API Reference](#api-reference)
  - [Response & Error Contract](#response--error-contract)
  - [Endpoints](#endpoints)
  - [Quick Verification (`curl`)](#quick-verification-curl)
- [Database Migrations](#database-migrations)
- [CI/CD & Code Quality](#cicd--code-quality)
- [Production Deployment Checklist](#production-deployment-checklist)
- [Related Repository](#related-repository)
- [Author & License](#author--license)

---

## Key Features

- **Authentication & Authorization**:
  - Secure password hashing with `bcrypt` and stateless JWT Bearer authentication (`jsonwebtoken`).
  - Role-Based Access Control (`user`, `admin`) and account status checks (`active`, `banned`).
  - Optional authentication extractor (`OptionalClaims`) to enrich public feeds with per-user state (`is_liked`, `is_saved`).
- **Posts & Publishing Workflow**:
  - Full CRUD for Markdown posts with automatic URL slug generation (`slug`), cover images, and category association.
  - Separation between **Published** public feed (`GET /api/v1/posts`) and personal **Draft + Published** workspace (`GET /api/v1/posts/me`).
  - Lightweight `PostSummary` projection on list endpoints (omitting heavy Markdown bodies for fast pagination).
- **Engagement (Likes & Bookmarks)**:
  - Idempotent like/unlike and save/unsave endpoints with accurate aggregate counters (`like_count`, `save_count`, `comment_count`).
  - Dedicated paginated Saved Posts feed (`GET /api/v1/posts/saved`).
- **Reddit-Style Nested Comments**:
  - Multi-level comment tree (`parent_id`, `root_id`, `depth`) with lazy-loaded replies (`GET /api/v1/comments/{id}/replies`) for responsive mobile & desktop rendering.
  - Image attachment support (`image_url`) alongside plain text.
  - Soft-delete preservation (`is_deleted`) for comments that have child replies, keeping thread context intact.
- **User Profiles & Categories**:
  - Self-service profile editing (`display_name`, `bio`, `avatar_url`) via `GET/PATCH /api/v1/auth/me`.
  - Public author profile pages (`GET /api/v1/users/{username}`) with aggregated post & like stats.
  - Category browsing and admin-guarded category management.
- **Enterprise Engineering Standards**:
  - Unified JSON envelope (`ApiResponse<T>`) and custom extractors (`AppJson`, `AppPath`, `AppQuery`) that convert malformed payloads/UUIDs into clean `400 Bad Request` JSON responses.
  - Structured request/response logging (`tracing` + `tower_http::trace::TraceLayer`).
  - Configurable CORS whitelist, PostgreSQL health probe (`/health`), and graceful `SIGINT`/`SIGTERM` shutdown.

---

## Architecture

```mermaid
flowchart LR
    Client["Client / Next.js FE"] --> MW["Tower Middleware\n(CORS · TraceLayer)"]
    MW --> Router["Centralized Router\n(/health · /api/v1/*)"]
    Router --> Handlers["Feature Handlers\n(AppJson · AppPath · Claims)"]
    Handlers --> Services["Service Layer\n(Validation · Business Rules · AuthZ)"]
    Services --> RepoTrait["Repository Trait\n(async-trait)"]
    RepoTrait --> PgRepo["PostgreSQL Repository\n(SQLx Compile-Time Queries)"]
    PgRepo --> DB[("PostgreSQL 15+")]
```

### Design Principles

1. **Strict Layer Separation**: Handlers deal strictly with HTTP extraction/response mapping; business logic and permission checks live in Services; SQL queries are encapsulated behind Repository traits.
2. **Centralized Route Manifest**: All `/api/v1` endpoints are registered in a single source of truth ([`src/routes.rs`](src/routes.rs)), making API surface auditing effortless.
3. **Typed Error Translation**: `sqlx::Error` variants (unique violation, foreign key violation, row not found, pool timeout) are translated centrally into `RepositoryError` → domain errors → consistent HTTP `AppError` JSON responses.

---

## Project Structure

```text
niis-be/
├── .github/
│   └── workflows/
│       └── sql-check.yml            # CI: PostgreSQL service + migrations + SQLx offline check
├── .sqlx/                           # Offline SQLx query metadata for compile-time checks
├── migrations/
│   ├── 20260101000000_init_schema.sql
│   ├── 20260102000000_nested_comments.sql
│   ├── 20260103000000_comment_image.sql
│   └── 20260104000000_user_profile.sql
├── src/
│   ├── main.rs                      # Bootstrap: config, DB pool, CORS, tracing, /health, shutdown
│   ├── routes.rs                    # Centralized /api/v1 route table
│   ├── core/
│   │   ├── error.rs                 # AppError & RepositoryError with IntoResponse mapping
│   │   ├── extractors.rs            # AppJson, AppPath, AppQuery (clean JSON 400 errors)
│   │   ├── pagination.rs            # PaginationQuery & PaginatedResponse<T>
│   │   ├── response.rs              # Standardized ApiResponse<T> wrapper
│   │   └── state.rs                 # AppConfig::from_env() & shared AppState
│   ├── features/
│   │   ├── auth/                    # Register, login, JWT claims, /auth/me, public profiles
│   │   ├── categories/              # Category CRUD & posts-by-category
│   │   ├── comments/                # Reddit-style nested comments & replies
│   │   └── posts/                   # Posts CRUD, drafts, likes, bookmarks
│   └── utils/
│       └── hash.rs                  # bcrypt hashing & verification utilities
├── .env.example                     # Environment variable template
├── Cargo.toml
└── Cargo.lock
```

---

## Tech Stack

| Layer | Technology | Version | Purpose |
| :--- | :--- | :--- | :--- |
| **Language** | Rust | Edition `2024` | Memory safety, zero-cost abstractions, high throughput |
| **Web Framework** | `axum` | `0.8.8` | Ergonomic async routing, extractors, middleware |
| **Async Runtime** | `tokio` | `1.49.0` | Multi-threaded async I/O & signal handling |
| **Database & ORM** | `sqlx` + PostgreSQL | `0.8` / PG `15+` | Async connection pool, migrations, compile-time SQL checks |
| **HTTP Middleware** | `tower-http` | `0.6` | Configurable CORS & structured HTTP request tracing |
| **Observability** | `tracing` & `tracing-subscriber` | `0.1` / `0.3` | Structured, leveled application logging |
| **Authentication** | `jsonwebtoken` + `bcrypt` | `10.3.0` / `0.15` | JWT signing/verification & password hashing |
| **Serialization** | `serde` / `serde_json` | `1.0` | Strongly-typed JSON request/response payloads |

---

## Getting Started

### Prerequisites

- **Rust** (stable toolchain supporting Edition 2024): [rustup.rs](https://rustup.rs/)
- **PostgreSQL 15+** (local instance, Docker, or Supabase)
- **SQLx CLI** (for migrations & offline metadata):
  ```bash
  cargo install sqlx-cli --no-default-features --features postgres
  ```

### 1. Clone & Configure Environment

```bash
git clone https://github.com/thien0709/niis-be.git
cd niis-be
cp .env.example .env
```

Update `.env` with your PostgreSQL connection string and a strong random `JWT_SECRET`:

```bash
openssl rand -hex 32
```

### 2. Setup Database & Run Migrations

```bash
sqlx database setup
```

*(Or if the database already exists: `sqlx migrate run`)*

### 3. Run the Server

```bash
# Development
RUST_LOG=info,tower_http=debug cargo run

# Production release build
cargo build --release
./target/release/niis-be
```

The server starts on `http://0.0.0.0:8080` by default.

### 4. Promote an Admin User (Optional)

Newly registered accounts default to the `user` role. To manage categories (`POST/PATCH/DELETE /api/v1/categories`), promote an account to `admin` in PostgreSQL and sign in again to refresh the JWT:

```sql
UPDATE users SET role = 'admin' WHERE username = '<your_username>';
```

### 5. Updating SQLx Offline Cache (After Modifying SQL Queries)

Whenever you add or change a `sqlx::query!` / `sqlx::query_as!` macro, regenerate `.sqlx/` metadata before committing so CI passes:

```bash
cargo sqlx prepare --workspace
```

---

## Environment Variables

See [`.env.example`](.env.example) for the full template.

| Variable | Required | Default | Description |
| :--- | :---: | :--- | :--- |
| `DATABASE_URL` | **Yes** | — | PostgreSQL connection URI (`postgresql://user:pass@host:port/db`) |
| `JWT_SECRET` | **Yes** | — | Secret key for signing/verifying HS256 JWT tokens (`openssl rand -hex 32`) |
| `HOST` | No | `0.0.0.0` | Network interface to bind the HTTP server |
| `PORT` | No | `8080` | TCP port to listen on |
| `DB_MAX_CONNECTIONS` | No | `10` | Maximum PostgreSQL pool connections |
| `CORS_ORIGINS` | No | `http://localhost:3000` | Comma-separated list of allowed frontend origins |
| `RUST_LOG` | No | `error` *(tracing default)* | `tracing_subscriber` log filter (e.g., `info,tower_http=debug`) |

---

## API Reference

Base URL: `/api/v1` (except `/health`).

### Response & Error Contract

All JSON endpoints return a consistent envelope (resource deletion endpoints `DELETE /posts/{id}`, `DELETE /comments/{id}`, and `DELETE /categories/{id}` return `204 No Content` with an empty body).

**Success (`200 OK` / `201 Created`)**
```json
{
  "success": true,
  "data": { ... }
}
```

**Paginated Success** *(query params: `?page=1&limit=10`, with `limit` clamped to `1..=100`)*
```json
{
  "success": true,
  "data": {
    "items": [ ... ],
    "total": 42,
    "page": 1,
    "limit": 10,
    "total_pages": 5
  }
}
```

**Error (`4xx` / `5xx`)**
```json
{
  "success": false,
  "error": {
    "code": "BAD_REQUEST",
    "message": "Invalid input payload"
  }
}
```

| HTTP Status | Error Code | Typical Cause |
| :--- | :--- | :--- |
| `400` | `BAD_REQUEST` | Validation failure, malformed JSON, invalid UUID/query param |
| `401` | `UNAUTHORIZED` | Missing, expired, or invalid Bearer JWT token |
| `403` | `FORBIDDEN` | Insufficient role (e.g., non-admin) or not resource owner |
| `404` | `NOT_FOUND` | Requested post, comment, category, or user does not exist |
| `409` | `CONFLICT` | Duplicate username, category name, or unique constraint violation |
| `500` | `INTERNAL_SERVER_ERROR` | Unexpected server/database error (logged internally via `tracing`) |
| `503` | `SERVICE_UNAVAILABLE` | Database unreachable on `/health` probe |

---

### Endpoints

#### System

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | Public | Liveness & PostgreSQL connectivity probe (`SELECT 1`) |

#### Auth & Users

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `POST` | `/api/v1/auth/register` | Public | Register a new account |
| `POST` | `/api/v1/auth/login` | Public | Authenticate and receive JWT + user profile |
| `GET` | `/api/v1/auth/me` | Bearer | Get current authenticated user profile |
| `PATCH` | `/api/v1/auth/me` | Bearer | Update `display_name`, `bio`, or `avatar_url` |
| `GET` | `/api/v1/users/{username}` | Public | Get public author profile & aggregated stats |
| `GET` | `/api/v1/users/{username}/posts` | Optional | Paginated published posts by a specific author |

#### Posts & Interactions

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/posts` | Optional | Paginated published posts (`?page=1&limit=10`) |
| `POST` | `/api/v1/posts` | Bearer | Create a new post (draft or published) |
| `GET` | `/api/v1/posts/me` | Bearer | Paginated list of caller's own drafts & published posts |
| `GET` | `/api/v1/posts/saved` | Bearer | Paginated list of caller's bookmarked posts |
| `GET` | `/api/v1/posts/slug/{slug}` | Optional | Get full post detail by slug (includes `is_liked`, `is_saved`) |
| `PATCH` | `/api/v1/posts/{id}` | Bearer (Owner/Admin) | Update title, content, cover, category, or published status |
| `DELETE` | `/api/v1/posts/{id}` | Bearer (Owner/Admin) | Delete a post |
| `POST` | `/api/v1/posts/{id}/like` | Bearer | Like a post (idempotent) |
| `DELETE` | `/api/v1/posts/{id}/like` | Bearer | Remove like from a post |
| `POST` | `/api/v1/posts/{id}/save` | Bearer | Bookmark a post (idempotent) |
| `DELETE` | `/api/v1/posts/{id}/save` | Bearer | Remove bookmark from a post |

#### Comments (Nested Tree)

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/posts/{id}/comments` | Public | Paginated top-level comments for a post |
| `POST` | `/api/v1/posts/{id}/comments` | Bearer | Create a top-level comment or reply (`parent_id`, optional `image_url`) |
| `GET` | `/api/v1/comments/{id}/replies` | Public | Paginated child replies for a specific comment |
| `PATCH` | `/api/v1/comments/{id}` | Bearer (Owner) | Edit comment content or image |
| `DELETE` | `/api/v1/comments/{id}` | Bearer (Owner/Admin) | Delete comment (soft-deletes if it has child replies) |

#### Categories

| Method | Path | Auth | Description |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/categories` | Public | List all categories |
| `POST` | `/api/v1/categories` | Bearer (Admin) | Create a new category |
| `PATCH` | `/api/v1/categories/{id}` | Bearer (Admin) | Update category name/description |
| `DELETE` | `/api/v1/categories/{id}` | Bearer (Admin) | Delete a category (posts remain intact with `category_id = NULL`) |
| `GET` | `/api/v1/categories/{id}/posts` | Optional | Paginated published posts within a category |

---

### Quick Verification (`curl`)

```bash
# 1. Health check
curl -s http://localhost:8080/health | jq

# 2. Login and capture JWT
TOKEN=$(curl -s -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"niis","password":"your_password"}' | jq -r '.data.token')

# 3. Fetch current user profile
curl -s http://localhost:8080/api/v1/auth/me \
  -H "Authorization: Bearer $TOKEN" | jq
```

---

## Database Migrations

Migrations are versioned sequentially in [`migrations/`](migrations/):

| Migration | Summary |
| :--- | :--- |
| `20260101000000_init_schema.sql` | Core tables (`users`, `categories`, `posts`, `post_likes`, `post_saves`, `comments`) & indexes |
| `20260102000000_nested_comments.sql` | Reddit-style comment hierarchy (`parent_id`, `root_id`, `depth`, `is_deleted`) |
| `20260103000000_comment_image.sql` | Image attachment column (`image_url`) on `comments` |
| `20260104000000_user_profile.sql` | Public profile fields (`bio`, `avatar_url`) on `users` |

---

## CI/CD & Code Quality

The GitHub Actions workflow ([`.github/workflows/sql-check.yml`](.github/workflows/sql-check.yml)) runs automatically on every push and pull request to `dev` and `main`:

1. Spins up a clean **PostgreSQL 15** service container.
2. Executes `sqlx database setup` to validate all SQL migrations from scratch.
3. Runs `cargo sqlx prepare --check --workspace` to guarantee every SQL query in Rust matches the live schema and `.sqlx/` offline cache is up to date.

Recommended local pre-commit checks:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
SQLX_OFFLINE=true cargo check
```

---

## Production Deployment Checklist

- Generate a cryptographically strong `JWT_SECRET` (at least 32 random bytes) and store it in your secret manager.
- Set `CORS_ORIGINS` strictly to your production frontend domain(s) (e.g., `https://niis.is-a.dev`).
- Tune `DB_MAX_CONNECTIONS` according to your PostgreSQL / Supabase connection pool limits.
- Configure your orchestrator (Docker / Kubernetes / Railway / Fly.io / systemd) to poll `GET /health` for readiness and send `SIGTERM` for graceful shutdown.
- Run `sqlx migrate run` as part of your release pipeline before starting the new binary.

---

## Related Repository

- **Frontend Web App (Next.js + React + Tailwind CSS)**: [`thien0709/niis-fe`](https://github.com/thien0709/niis-fe)

---

## Author & License

Built & maintained by **Bach Xuan Thien** ([@thien0709](https://github.com/thien0709)) · [niis.is-a.dev](https://niis.is-a.dev)

Licensed under the [MIT License](LICENSE).
