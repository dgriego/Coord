# What keeps a studio's data safe

Checked 2026-12-22 by reading every route and attacking a running copy. The attacks that can be
repeated are in `crates/server/tests/it/attack.rs`, `access.rs` and `outside.rs`. This was our own
review, not an outside one.

## What protects what

| What | How |
|-|-|
| One studio from another | Each has its own database file and folder. A request picks its studio from the session or link, never from an id in the request |
| Who may do what | A route can't be added without saying who it's for. A test asks every route as everyone it isn't for, and with real ids from another studio |
| Costs, markup, margin | `model::items` removes them on the server. Client and contractor shapes have no field for them. People without costs can't set a cost or a markup either, so they can't work one out from the price |
| Vendor paperwork | Stored as private: refused to people without costs, and never usable as an item's photo |
| Private links | 256-bit tokens after a `#`, so they stay out of server logs. Only a hash is stored. The cookie works for one link, and turning a link off works at once |
| Passwords | Argon2id, at least 10 characters. Ten wrong tries lock that email for 15 minutes. Four are checked at a time, so a crowd can't use up the memory |
| Signatures | Each names the version that was on screen. If the words, answers or amounts changed since, nothing is signed |
| Payments | The same amount, day and note on the same document is refused the second time |
| Undo | Deleted items keep their costs on the server for an hour, so nobody is sent a cost they can't see |
| Sessions | Random, stored as a hash, HttpOnly, SameSite=Lax, and Secure on https. 30 days. Removing a person signs them out everywhere. A new password needs the old one and signs out every other device |
| Forged requests | Every change needs a header that another site can't send, and no other site is allowed in (no CORS) |
| Pages | The content policy allows only our own scripts and no framing. Private answers are never stored by the browser. On https, browsers are told to stay on https |
| Files | Type is read from the content: JPEG, PNG, WebP, GIF and PDF only, 25 MB. Names never become paths |
| Photos | Place, time, device and comments are removed before a photo is stored. A picture too big to open safely is left out of PDFs |
| Product links | Only public web addresses on the usual ports, checked again on every redirect and on the address really used. 5 seconds, 3 MB |
| Money | Whole cents, within the money policy's limits. Signing twice, or paying what's due twice, counts once. A sent proposal is frozen |
| Logs | Route patterns, status and time. Errors say what kind of thing broke, never what it held |
| The data folder | Only the account that runs Coord can open it |
| Your laptop | Without a public address, Coord answers only that computer. The demo won't start on a public one |

## Not covered yet

Most important first.

1. **No reset for a forgotten password.** An owner can remove a person and invite them again. An
   owner who forgets their own is locked out.
2. **Deleting a project leaves its files on disk**, a signed contract included. Replaced photos stay
   too. Deleting the whole studio does remove everything.
3. **Sign-up is open to anyone** and says when an email already has an account. Nothing limits tries
   by address, so one password can be tried on many emails.
4. **A stranger who knows an email can lock it** for 15 minutes at a time.
5. **Links don't expire.** They work until someone turns them off, also after a project is archived.
   Whoever holds a link can use it, and signing needs only a typed name.
6. **People without costs see actual freight**, and any member can send proposals, change client
   details and turn off client links. Decide if that's right for each studio.
7. **Data isn't encrypted on disk** by Coord, and there is no two-step sign-in, no list of who read
   what, and no virus scan. PDFs and GIFs keep their own details.
8. Lists of time entries and notes have no pages. They were fast with 400
    entries; years of them were not timed.

## Before going live

1. Set `COORD_URL` to the https address, and `COORD_SECRET` to 48 random characters
   (`openssl rand -hex 24`). Keep a copy of the secret somewhere safe: every private link is made
   from it, and without it links can't be copied again. Whoever has it and the data has every link.
2. Put a reverse proxy in front for https. Let only the proxy reach Coord's port. Give it a 30 MB
   body limit, a 30 second limit on slow requests, and a limit per address on `/api/login`,
   `/api/signup`, `/api/join` and `/api/public/open`. Don't let it log cookies or request bodies.
3. Close sign-up at the proxy once your studio exists. Inviting people still works.
4. Run Coord as its own user, on an encrypted disk, with the data folder on it.
5. Back up the whole data folder every day, encrypted, somewhere else. Use SQLite's own backup or
   stop Coord first, because copying a live database can miss its newest pages. Restore one as a test.
6. Fix 1, 2 and 3 above before real client contracts go through it.
7. Start with an empty data folder, never one that held the demo.
8. Run `cargo audit` and `npm audit`, and again every month.
9. Decide how long to keep clients' data after a project ends, and write it down for them.
10. Ask someone outside the team to test it before other studios sign up.
