# POC — Architecture hexagonale avec Laravel for Rust

Full-stack Laravel for Rust application with an Inertia + React + TypeScript +
Tailwind frontend. Its business core is deliberately kept out of the framework:
read `README.md` before changing anything.

## The one rule

`crates/booking-domain` and `crates/booking-application` must never depend on
`laravel-rust`. They hold the entities, the domain services, the ports and the
use cases, and the whole point of this project is that they compile without the
framework. CI enforces it with `cargo tree`; keep it that way.

That rule decides where new code goes:

- a business rule, an invariant, a state transition → `crates/booking-domain`;
- orchestration of several domain objects, or a new use case →
  `crates/booking-application`, behind a new inbound port trait;
- anything that names HTTP, SQL, Inertia, mail or the clock → `src/`.

## Project Layout

- `crates/booking-domain/` — entities, value objects, domain services, domain
  errors, and the **outbound ports** (`BookingRepository`,
  `ResourceRepository`, `Clock`, `Notifier`).
- `crates/booking-application/` — use cases, the **inbound ports**, and the
  in-memory doubles of the outbound ports (`booking_application::testing`).
- `src/app.rs` — the composition root: migrations, auth, routing, middleware,
  and the only place that binds a port to an implementation.
- `src/routes/` — route definitions (`web.rs`, `api.rs`).
- `src/http/handlers/` — inbound HTTP adapter, organized by resource. Handlers
  take `Inject<dyn CreateBooking>`, never a concrete use case.
- `src/http/presenter.rs` — domain entities as Inertia props.
- `src/http/domain_errors.rs` — the single place that turns a domain error into
  an HTTP status and a sentence a user can read.
- `src/console/` — inbound console adapter and the schedule.
- `src/infrastructure/` — outbound adapters: PostgreSQL repositories, clock,
  notifier, and the row ↔ aggregate mapper.
- `src/models/` — Laravel models. These are **rows**, not the domain, hence the
  `Record` suffix.
- `database/migrations/`, `database/seeders/` — schema and demo data.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — acceptance tests against a real database.

## Commands

- Run every test: `cargo test --workspace` (a bare `cargo test` only covers the
  shell crate, not the domain or the use cases)
- Run app commands: `cargo run -- <command>` (e.g. `migrate`, `db:seed`,
  `route:list`, `booking:expire-pending`)
- Lint Rust: `cargo clippy --workspace --all-targets`
- Format Rust: `cargo fmt --all`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs
  from Laravel PHP or other Rust frameworks. The complete Markdown
  documentation ships in the framework's own repository under `docs/`, not in
  the published crate, so the `writing-laravel-rust-apps` skill's
  `docs-path.sh` finds nothing.
- Keep handlers lean and resource-oriented, using the standard CRUD actions. An
  operation that doesn't fit them becomes a sub-resource module, as
  `bookings/confirmations.rs` and `bookings/cancellations.rs` do.
- Validate **format** in `#[laravel::input]` structs and leave **rules** to the
  domain. Duplicating a business rule as an annotation would create two truths,
  and only one of them is covered by the domain's tests.
- Comments explain a non-obvious *why*, and this project comments more than the
  framework's house style recommends: it is an explanatory artefact, and its
  four sibling ports (Symfony, Quarkus, Go, Adonis) are commented the same way.
  Comments in Rust are in French without accents, matching the Go port; prose
  meant for humans (README, UI strings, TypeScript) keeps its accents.
- A new business rule needs a test in `crates/booking-domain`, not an
  acceptance test. Acceptance tests cover the wiring: authentication,
  authorization, validation, and the shape of the Inertia page.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — application structure, resource handlers,
  action functions, and Rust style.
- `database-and-models` — models, typed queries, forward-only migrations,
  schema builder, and factories.
- `validation-and-input` — typed request bodies (`Valid<T>`), query structs
  (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — session authentication, auth pages, and policies.
- `queues-and-workflows` — queued jobs, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — feature tests, database and factory setup,
  faking subsystems.
- `inertia-frontend` — Inertia v3 + React pages, forms, shared props, and Vite
  Plus assets.
