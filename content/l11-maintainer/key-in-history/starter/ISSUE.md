# A Tallowbook key is in the repository #180

**Open** · opened on 2026-12-21 by **nashdown** · labels: `security`, `cli` · assigned to you

---

**nashdown** commented on 2026-12-21

Tallowbook's security team wrote to the maintainers' address this morning. Their message is below. Our repository is public, so anything in it has been readable by anyone since the day it was pushed.

> **From:** Tallowbook Security
> **Subject:** An account key for "hourline" found in a public repository
>
> Our scanning found a Tallowbook account key belonging to your account in the public repository git.example.org/hourline/hourline. Its first group is K7QM. (Our account keys are `TLWB-` followed by five groups of four capital letters and digits.)
>
> Anyone who has read the repository can use this key to send imports to your account and to read your invoices and your clients' names. We recommend revoking it now, from the Keys page of your account settings, and making a new one for your own imports. We have not revoked it ourselves, as that would stop imports you rely on without warning.

I've looked through the source on `main` and I can't find it. `hourline invoice` takes the key from `TALLOWBOOK_KEY` these days.

---

**tbirchwood** commented on 2026-12-21

That'll be from before #176, when I took it out of the source. Isn't it gone, then? If it's somewhere I missed, I'm sorry.

---

**nashdown** commented on 2026-12-21

No apology needed: the review missed it too, and CONTRIBUTING.md already said never to commit a secret. The rule didn't stop it; something that checks for us will.

I've made you a maintainer, here and on our Tallowbook account, so you can do everything this needs. Please:

1. Find out where it is, and when it came in.
2. Deal with it, in the right order. Whatever you rewrite, keep everyone's commits as they were: the history is how we find out why things are the way they are.
3. Make sure the next one is caught before anyone reviews it, let alone merges it.
