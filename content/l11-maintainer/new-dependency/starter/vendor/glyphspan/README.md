# glyphspan

How many columns of a terminal a piece of text takes up. Most characters take one; the wide characters of Chinese, Japanese and Korean text, and full-width forms, take two. `glyphspan::width("日本")` is 4.

The ranges of wide characters are in `data/wide.txt`, one range to a line, and the build script turns them into a table, so moving to a newer Unicode version is a change to that one file.

Licensed under MIT or Apache-2.0, at your option.
