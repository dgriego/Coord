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

## Check it

```
cargo test                                      # money rules, and every route through the front door
cd web && npx tsc --noEmit && npx vitest run    # the app's own logic
npm run build && cargo build -p coord && npm run e2e   # the daily jobs, in a browser
npm run e2e:desk   # every story in docs/acceptance.md, on the first version of the screens (then `npm run build` again)
```

## Two looks, one server

`web/src/house` is the app: a neighborhood of small houses, and each project's rooms under its own. The rooms,
cards and open item are the ones in `web/src/screens/project`, given a `CardLook`. Papers that are read
or signed (contracts, invoices, schedules, settings) and the order board use the screens in
`web/src/screens` on a plain sheet, through `house/Paper.tsx`. The first version, with its sidebar and Daybook, still builds
with `VITE_LOOK=desk`. It's kept to compare against and because its stories cover the money and the
rules. A project's house style is drawn twice: whole in `house/Facade.tsx` (`HOUSES`), and as the roof over its rooms in
`house/Top.tsx`. To add a style, add it to `HouseStyle` in Rust and TypeScript asks for both. Classes in `house.css` must not share a name with `web/src/styles`: both load on one page.

## The try-it page

The whole app, server included, can run inside one web page with nothing behind it. `crates/browser`
is the same server compiled for the browser, and `web/demo` is the page around it: a switch between
the studio, a client and a vendor, over one made-up studio kept in that browser. Pasting a product
link doesn't work there, because a page can't read other shops.

Needs clang, lld, wasi-libc, libclang-rt-18-dev-wasm32 and binaryen (`apt install`), and
`rustup target add wasm32-wasip1`.

```
export CC_wasm32_wasip1=clang AR_wasm32_wasip1=llvm-ar
export CFLAGS_wasm32_wasip1="--target=wasm32-wasi --sysroot=/usr -isystem /usr/include/wasm32-wasi"
cargo build -p coord-browser --target wasm32-wasip1 --profile browser
mkdir -p web/demo-server
wasm-opt -Oz --enable-bulk-memory --enable-sign-ext --enable-mutable-globals \
  --enable-nontrapping-float-to-int --enable-multivalue --enable-reference-types \
  target/wasm32-wasip1/browser/coord_browser.wasm -o web/demo-server/coord_browser.wasm
cd web && npm run demo      # writes web/demo-dist, ready for any static host
```
