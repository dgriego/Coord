import { Button } from "../ui/index.tsx"

export function Off({ offline = false }: { offline?: boolean }) {
  return <main class="outside off">
    <div class="off-cloth" aria-hidden><i /><i /><i /></div>
    <h1>{offline ? "You're offline" : "This link has been put away"}</h1>
    <p>{offline ? "Your page is still here. It opens as soon as you're connected." : "It may have been replaced by a newer one. Try the link in your latest message, or ask the studio to send it again."}</p>
    {offline && <Button size="lg" onClick={() => location.reload()}>Try again</Button>}
  </main>
}
