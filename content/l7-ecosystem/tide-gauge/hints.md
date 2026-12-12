<!-- stage: core -->
Each line is one small decision: skip it, turn it into a `Reading`, or stop with an error. To name the line in the error, you need to know which line you're on as you go, and to stop at a bad line without reading on, you need to be looking at one line at a time.

---

`lines()` hands you the lines one by one, each an `io::Result<String>`, and `?` either gives you the line or returns the reader's error from `read_readings`. `enumerate` numbers anything an iterator gives, from 0. `str::split_whitespace` splits a line into its fields, however many spaces are between them, and `str::parse::<f64>` reads a height.

---

It all happens in `read_readings`, in one loop over the numbered lines that pushes onto a `Vec` as it goes. The fiddly part is a bad line, which can be bad in three ways. Do the field work in a small helper of your own that returns an `Option<Reading>`, so that the loop has one place where `None` becomes the `InvalidData` error with the line's number.

<!-- stage: stretch1 -->
The report has two halves: working out which readings are high and low water, and getting the text out to whatever `out` is. Work in metres until the moment you write a number. For the second half, what does a `BufWriter` do with what you've written if nobody tells it to pass it on?

---

`writeln!(out, ...)` works with any `Write` and returns an `io::Result<()>`, so each one can end in `?`. `Write::flush` sends on whatever a writer is holding. `f64` isn't `Ord`, so `Iterator::max` won't take heights, but `>` and `<` compare them, and `{:.2}` in a format string gives two decimal places.

---

In `write_report`, find high and low water before writing anything, with a loop or `Iterator::reduce` that keeps whichever of two readings is higher (or lower), and give `Units` a method that turns metres into its own units, and one for its short name. The last thing `write_report` does is the one that makes the `BufWriter` test pass. `save_report` needs nothing new: it gives `write_report` a writer of its own making.

<!-- stage: stretch2 -->
Before `run` can write anything, it has to make sense of its arguments and find its readings. Which of the arguments is the first one the program cares about? And what does `run` hand to `read_readings` when the readings are in a file?

---

`Iterator::skip` passes over items, and `next` takes the next one, or you can `collect` the arguments into a `Vec` and `match` its slice against patterns such as `[path]`. `File::open` gives a `File`, which `BufReader::new` makes into a `BufRead`. `io::Error::new(error.kind(), ...)` makes an error of the same kind as another with your own message, and `map_err` swaps one error for another on the way to a `?`.

---

The awkward part of `run` is where the readings come from: `stdin` and a `BufReader<File>` are different types, so one `let` can't hold either. Let each branch of the `if` make its own call to `read_readings`, where each call has a type of its own, or put both readers in a `Box<dyn BufRead>`.

<!-- stage: stretch3 -->
There are three new pieces: choosing the units, naming the report's file, and the second argument. Two of them can be written and tested without touching `run` at all, so start there.

---

`Option::as_deref` turns an `Option<String>` into an `Option<&str>`, which a `match` can compare with string literals. `Path::file_stem` gives a file's name without its last extension, as an `&OsStr`, the path world's `&str`; `to_os_string` makes it an `OsString` you can add to.

---

The trap is in `report_path`. `with_extension` replaces whatever follows the last dot of the path you hand it, and it can't tell an extension from a dot that belongs to the name, so what you give it matters: `pier.north` would come back as `pier.report`. Build the file name from the stem yourself, as an `OsString`, and join it to the folder once it's whole.
