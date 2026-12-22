import "@fontsource-variable/inter"
import "./styles/base.css"
import "./styles/ui.css"
import { render } from "preact"
import { lazy, Suspense } from "preact/compat"
import { useEffect } from "preact/hooks"
import { session } from "./api/client.ts"
import { forgetEverything } from "./api/data.ts"
import { loadMe, me } from "./me.ts"
import { path } from "./router.tsx"
import { Layers } from "./ui/index.tsx"

/** `VITE_LOOK=desk` builds the first version of the studio's side. */
const Shell = import.meta.env.VITE_LOOK === "desk" ? lazy(() => import("./shell/index.tsx")) : lazy(() => import("./house/index.tsx"))
const SignIn = lazy(() => import("./screens/signin/index.tsx"))
const Join = lazy(() => import("./screens/signin/Join.tsx"))
/** A client's, vendor's or contractor's page. Never loads the studio's app. */
const Outside = lazy(() => import("./outside/index.tsx"))

function App() {
  const at = path.value.split("?")[0]
  const outside = at === "/open"
  useEffect(() => { if (!outside) void loadMe() }, [])
  return <Suspense fallback={null}>{outside ? <Outside /> : at === "/join" ? <Join /> : me.value === undefined ? null : me.value === null ? <SignIn /> : <Shell />}</Suspense>
}

session.ended = () => { forgetEverything(); me.value = null }
document.documentElement.dataset.theme = localStorage.getItem("theme") ?? "light"
render(<><App /><Layers /></>, document.getElementById("app")!)
