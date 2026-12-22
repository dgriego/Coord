// A private link and a message that's ready to go with it.
import { Copy, Mail } from "lucide-preact"
import { useState } from "preact/hooks"
import { Button, copy, Dialog } from "../../ui/index.tsx"
import "../../styles/billing.css"

type Props = { title: string; url: string; message: string; subject: string; email?: string; onClose: () => void }
export function ShareDialog({ title, url, message, subject, email = "", onClose }: Props) {
  const [text, setText] = useState(`${message}\n\n${url}`)
  return <Dialog title={title} onClose={onClose}>
    <p class="muted" style={{ marginTop: 4 }}>Send this however you normally would. The link is private, and only works for this.</p>
    <textarea class="textarea share-text" aria-label="Message" value={text} onInput={(e) => setText(e.currentTarget.value)} />
    <div class="dialog-foot share-foot">
      <Button look="ghost" onClick={() => copy(url)}>Just the link</Button>
      <span class="grow" />
      <a class="btn" href={`mailto:${encodeURIComponent(email)}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(text)}`}><Mail />Email it</a>
      <Button look="primary" autofocus onClick={async () => { await copy(text, "Message copied"); onClose() }}><Copy />Copy message</Button>
    </div>
  </Dialog>
}
