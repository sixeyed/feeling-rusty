# Valid row rejected with "unexpected `"` after closing quote" (#87)

**Opened by mkowalczyk** · labels: `bug`, `needs-triage`

**sepval version:** 0.4.2 (upgraded from 0.3.4 last week)
**Rust:** stable, Linux x86_64

## What happens

We load a nightly export of delivery notes with sepval. It is an ordinary CSV file, about 41,000 rows and 3.4 MB. Since the upgrade the load fails most nights with an error like this:

```
line 5312: unexpected `"` after closing quote
```

Here is line 5312 from last night's file:

```
5312,"Hartley & Sons","Leave at the ""back gate"", not reception",2026-11-12
```

As far as I can tell that is valid. The doubled quotes are how your README says to put a quote inside a quoted field.

## What I expected

Four fields, the third one being `Leave at the "back gate", not reception`.

## What I've tried

- If I copy that one line into a file by itself, it parses fine. Same with the header plus that line.
- I tried cutting the file down to something I could attach. When I deleted the first thousand rows, line 5312 (now 4312) parsed, and the error moved to a completely different row much further down. That row also has doubled quotes in it and also looks valid.
- Deleting rows *after* the failing one makes no difference.
- Thousands of our rows have doubled quotes and nearly all of them are fine. It is only one or two per file, and not the same ones from night to night.
- I have not seen a row without doubled quotes fail.
- 0.3.4 reads all of these files without complaint.

The code is nothing special:

```rust
let file = File::open(&path)?;
for record in sepval::Reader::new(file) {
    let record = record?; // <- the error comes out here
    import(&record)?;
}
```

Sorry, I can't share the real file because it has customer data in it. Happy to run anything you want me to try.

---

**mkowalczyk** commented two days later:

One more thing, which may or may not be related, but it is quoted fields again so I'll put it here. A different export has its columns padded, and we read it with `Dialect::new().trim(true)`:

```
id   , name , note
1    , Ana  , "likes tea"
2    , Bo   , "no sugar"
3    , Cy   , none
4    , Di   , "oat milk"
```

I would expect the id column to come back as `1`, `2`, `3`, `4`. What I get is `1`, `2    `, `3    `, `4`: the padding is still on two of them. The other columns are fine on every row. This one happens every time, with this exact input.

---

**sepval-maintainers** commented:

Thanks for the careful report. Confirmed on `main`. Marking this `help wanted`: whoever picks it up, please read CONTRIBUTING.md first. The second problem can go in the same pull request if it turns out to be close by, otherwise open a new issue for it.
