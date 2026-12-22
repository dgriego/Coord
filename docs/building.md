# How Coord is built

One Rust program (axum + SQLite) serves the API and a small Preact app embedded in it. There is
nothing else to run.

**Why.** A request costs about a millisecond because the database is in the same process, so the app
feels instant without caches or tricks. One program and a folder of files is the least a one-person
team can operate. The compiler checks money types (`Cents`, `Ppm`, `Milli`, `Secs` can't be mixed),
and the web app's types are generated from the Rust ones, so they can't drift. Elixir would earn its
place with live collaboration, which Coord doesn't need yet.

**Each studio is its own database file**, `data/studios/<id>/studio.db`. A query can't reach another
studio even by mistake, and deleting a studio deletes its folder. `control.db` only knows who can
sign in and which links are live.

```
crates/core     wire types and money rules. `cargo test -p coord-core` regenerates web/src/api/types.ts
crates/server   access.rs (who can reach what), model.rs (items, prices, stages), routes/ (one file per area)
crates/paper    PDFs
web             the app
docs            vision, needs, money policy, API
```

## House rules

- A route is added with `api.get(path, Who::…, handler)`. There is no way to add one without saying
  who it's for, and `tests/it/access.rs` checks every route against everyone else.
- Validate with `check::` where a request comes in, once. Inside, trust the types.
- Read inside `db.read`, write inside one `db.write`: an `Err` undoes all of it.
- Items are read only through `model::items`, which hides costs. Load lists with one query and
  `rarray`, never a query per row. Every filter, join and sort column has an index.
- Error messages are for the person reading them: what happened, what to do. They never repeat what
  was typed.
- Log activity with `model::log` for anything a teammate would want to know happened.
- Files stay under 300 lines and functions under 40. Plain names. Comments say why, not what.
- Test behavior through the front door (`tests/it`). Money and access get the most.

## Run it

```
cd web && npm install && npm run build && cd ..
cargo run --release -- demo      # http://localhost:4000 with a sample studio
```

While working: `cargo run -- demo` and `npm run dev` in `web/` (http://localhost:5173).
