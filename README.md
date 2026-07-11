# DMS DEMO

A small document management system prototype with a Rust/Axum API and a Next.js frontend. The current milestone provides local account registration, administrator approval, and JWT login.

## Requirements

- Rust toolchain
- Node.js 20+
- pnpm 10

## Local setup

1. Install JavaScript dependencies:

   ```bash
   pnpm install
   ```

2. Copy the environment templates:

   ```bash
   cp .env.example .env
   cp apps/web/.env.example apps/web/.env.local
   ```

3. Replace `JWT_SECRET` and `BOOTSTRAP_ADMIN_PASSWORD` in `.env`. The JWT secret must contain at least 32 characters. Remove both bootstrap administrator variables if an initial administrator is not needed.

4. Start both applications:

   ```bash
   pnpm dev
   ```

The frontend is available at `http://localhost:3000`; the API listens on `http://localhost:8080` by default.

## Account workflow

1. A user submits `/signup` and receives a pending account.
2. The bootstrap administrator signs in through `/login`.
3. The administrator dashboard lists pending users and activates approved accounts. The same operations are available through `GET /api/users` and `PATCH /api/users/{id}/activation` with a bearer token.
4. The activated user can sign in.

OAuth is intentionally not exposed in the UI yet. Browser tokens use `localStorage` for this prototype; production deployment should move session issuance to secure, `HttpOnly`, `SameSite` cookies.

## API endpoints

| Method  | Path                         | Access                       |
| ------- | ---------------------------- | ---------------------------- |
| `GET`   | `/health`                    | Public                       |
| `POST`  | `/api/auth/register`         | Public                       |
| `POST`  | `/api/auth/login`            | Public, active accounts only |
| `GET`   | `/api/auth/me`               | Authenticated bearer token   |
| `GET`   | `/api/users`                 | Administrator bearer token   |
| `PATCH` | `/api/users/{id}/activation` | Administrator bearer token   |

## Validation

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
pnpm typecheck
pnpm lint
pnpm build
```

## Admin Account

- [Email: "admin@example.com"]
- [Password: "admin123456"]
