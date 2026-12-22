# Coord

Runs an interior design studio's projects: rooms and items, proposals, orders, install day, hours and
invoices. Clients, vendors and contractors each get a private page and need no account.

## Try it on your computer

You need [Rust](https://rustup.rs) and [Node](https://nodejs.org) 22 or newer.

```
cd web && npm install && npm run build && cd ..
COORD_DATA=/tmp/coord-demo cargo run --release -p coord -- demo
```

Open http://localhost:4000 and sign in with password `demo studio 2026`:

| | |
|-|-|
| sam@example.com | owns the studio |
| jo@example.com | a designer who sees costs |
| lee@example.com | an assistant who doesn't |

Everything in it is made up. For an empty studio, leave off `demo` and use a new folder.

## Find your way

| | |
|-|-|
| [docs/vision.md](docs/vision.md) | What Coord is, and what it won't be |
| [docs/designers.md](docs/designers.md) | What designers need, and how sure we are |
| [docs/money-policy.md](docs/money-policy.md) | Every rounding, tax and billing rule |
| [docs/building.md](docs/building.md) | How it's built, tested and run |
| [docs/security.md](docs/security.md) | What protects client data, what doesn't yet, and what to do before real use |
| [docs/api.md](docs/api.md) | Every route and who may use it |
