# Does it work for a designer?

Twelve stories to run from start to finish, on a phone where it says so. Each is told the way a
designer would tell it. The reasons behind them are in [designers.md](designers.md). Every amount follows
[money-policy.md](money-policy.md).

**Before you start.** Use a fresh studio with sales tax 8.25%, markup 35% and a 15-minute billing
increment. Work through the screens, not the API. Open client, vendor and contractor links in a
private window. Some stories need days to pass: say how you moved the clock.

**Every story also fails if**

- you had to be told where to click
- a cost, markup or margin shows on a client or contractor page, in its PDF or in the data behind it
- a number on screen, on the PDF and on the link differ by even a cent
- anything you typed is lost after a reload

**Known gaps.** Lines marked ◇ need something Coord doesn't have yet. Record them as gaps, not bugs.

## 1. The sofa with its own fabric

> "The Hollises love the Alder sofa in the Wren linen. The frame is $4,000 from the workroom. The
> linen is $120 a yard from the mill, and we need 14.5 yards sent to the workroom. Freight's about $650."

Add one item, propose it, sign as the client and record the payment. Send the orders. As the mill,
upload a cutting with its lot. Refuse it, then approve a second one.

**It worked if**

- There is one sofa on the wall. Its price is **$7,749.00**, and the client pays **$9,091.92** with
  $650.00 freight and $692.92 tax.
- There are two orders: $4,000.00 to the workroom and $1,740.00 to the mill, shipping to the workroom.
- The cutting reaches the Daybook by itself, beside the memo sample. The mill sees why the first was
  refused, and both lots are remembered.
- The sofa doesn't look further along than its slower half.
- ◇ I can see how long the mill will hold the fabric. ◇ The order says how to tag it for the workroom.

## 2. Yes to the sofa, no to the lamp

> "I sent the sofa, a $3,200 rug and a $480 lamp. She wants everything but the lamp. She's on her phone in
> a carpool line."

The rug has no freight and the lamp has $40. Decide and sign on a phone.

**It worked if**

- With all three, my copy totals **$13,118.82**. Once she signs, everyone sees **$12,555.92**.
- She never made an account, and knew what she would pay before signing.
- "Too tall for the console" is on the lamp, and I heard about it without asking her.
- The lamp can't be ordered. The sofa and rug can, only after $12,555.92 is recorded. Recording
  $6,000.00 first leaves $6,555.92 due and orders nothing.

## 3. The rug that misses install day

> "Install is the 14th. The rug people just told me the 19th. Would I have noticed?"

Set install day, order the rug, then have the vendor change the date on their link.

**It worked if**

- The Daybook tells me the rug misses install day, naming both dates, without a search.
- The install list puts it at risk and says why. Everything on time stays calm.
- Moving install day to the 20th clears the warning by itself.
- The client's page shows the new date plainly, with no alarm and no vendor name.

## 4. The table arrived cracked

> "The warehouse says the leg's split. I need the photo, I need the vendor told, and I can't let
> anyone think it's ready."

Receive a table as damaged on a phone, with a photo and a note. Later, receive the replacement.

**It worked if**

- It took under a minute, one-handed, and the photo is still on the table a week later.
- Until the replacement comes in good condition, the table is not ready to install and "room
  installed" doesn't sweep it up.
- The replacement clears the flag, and the damage stays in the history.
- ◇ I can see the last day to make a claim. ◇ The warehouse can report it without seeing what I paid.

## 5. The hours ran out

> "She prepaid $4,500 at $150 an hour. I don't want to eat the extra hours, and I don't want to
> surprise her."

Log 28 hours, then 7 more. Add $45.00 to the actual freight on an ordered item and bill it. Invoice.

**It worked if**

- The project says 30 hours are covered. I hear before they run out, not after.
- At 35 hours it says 5 hours past. Nothing is billed until I choose to.
- The invoice reads $5,250.00 of time, less $4,500.00, plus $45.00 freight: **$795.00**.
- A 52-minute entry counts as one hour. A non-billable hour uses up nothing.
- ◇ I can take a second payment that adds hours.

## 6. The last bill, with the retainer I've been holding

> "I hold $4,500 until the end. She gets a normal bill every month, and it comes off the last one."

Use held billing at $160 an hour. Invoice 10 hours. Then invoice 6 hours 15 minutes as the final bill,
with a $45.00 freight adjustment.

**It worked if**

- The first invoice is **$1,600.00** and doesn't touch the retainer.
- The final one shows $1,000.00 of time covered in full and **$45.00** still due for freight, because
  the retainer never pays for freight. It shows **$3,500.00** to refund.
- The client's copy explains this without me writing a note.

## 7. The electrician has last month's drawing

> "I moved to brass and added two sconces. He's on site today and I bet he's got the old one."

Issue a lighting schedule. Change a finish, change a quantity from 10 to 12, and give a new item tag
L-7. Look at the contractor's link before and after issuing again.

**It worked if**

- Before I issue it, he still sees the old version. He never sees half-made changes.
- I can't issue without a reason and a date for each change.
- Afterwards, the same link opens the new revision. What changed is obvious on a phone in daylight.
- My tags match the floor plan, and Coord didn't renumber any of them.

## 8. My junior runs the orders, not the margins

> "Sam is great and orders everything. Sam doesn't need to know what we make."

Turn costs off for one person. As them, open every screen, PDF, search result and order. Paste in
addresses copied from the owner.

**It worked if**

- They can still add items, move orders, receive goods and approve cuttings.
- Cost, markup and margin appear nowhere, including PDFs and the browser's network panel.
- Nothing looks broken or locked away. Missing numbers don't leave holes.
- Editing an item doesn't silently change its hidden cost. The owner checks before and after.

## 9. The vendor who went quiet

> "I sent it last week and heard nothing. I only find out when the client asks."

Set the waiting time to 5 days, send an order and let 6 days pass. Then confirm as the vendor.

**It worked if**

- The Daybook says who has gone quiet, for how long and what they owe us, with one clear next step.
- Setting it aside for a day brings it back tomorrow, not today.
- The vendor confirms from the link with no account, and sees nothing about my client.
- The card goes away by itself.
- ◇ If they confirm a different price or finish, I am told.

## 10. A new client, from yes to started

> "They said yes at dinner. I want the contract out tonight and the retainer in before I lift a finger."

Bring on a client with a $4,500.00 first payment. Send the contract, sign it on a phone and record
the payment. Do it again with the payment waived.

**It worked if**

- I typed the client's name once. It appears correctly in the contract.
- The project is pending until both the signature and the payment are in, in either order.
- While it is pending, I can't set a rate, and I'm told why kindly.
- Waiving the payment, plus a signature, makes it active. It becoming active feels like a good moment.
- I was ready to send within ten minutes of making the studio, contract upload included.

## 11. The living room is over

> "She said $25,000 for the living room. I don't want to find out at the end that we blew it."

Set the budget. Add the $7,749.00 sofa, the $3,200.00 rug, chairs at $8,400.00 and curtains at $6,480.00.
Then change the curtains to $5,480.00.

**It worked if**

- At **$25,829.00** I'm told the room is **$829.00** over, before I send anything.
- After the change it says $24,829.00, with **$171.00** left, and the warning goes.
- Planned, approved and paid are told apart at a glance, and declined pieces don't count as spent.
- It's clear whether freight and tax are in the number.

## 12. Four hundred orders on a Tuesday

> "Everything's in there. I just want the six that are in trouble."

Load 400 order lines across 12 projects and 40 vendors. Make 6 late or damaged. Use a laptop with a
trackpad, a laptop with a plain mouse, and the keyboard alone.

**It worked if**

- I found all six within ten seconds. The count says 6 and matches the list.
- Every column is easy to reach with each of the three. Nothing hides off to the right with no hint.
- Search, filters and moving a card answer in under a tenth of a second.
- Scrolling to the end shows all 400, once each. Coming back puts me where I was.
- Moving one by mistake is undone in one step.

## After a run

For each story write: passed, failed or gap; the moment you hesitated; and the words you would have
used instead. One hesitation is worth reporting even when the story passed.
