# The Design of Everyday Things

An independent study companion to Don Norman's *The Design of Everyday Things*, **revised and expanded 2013 edition**, Basic Books, ISBN 9780465050659. The [author's full web outline](https://jnd.org/books/the-design-of-everyday-things-revised-and-expanded-edition/) supplies the topic order; the [publisher's edition page](https://www.hachettebookgroup.com/titles/don-norman/the-design-of-everyday-things-revised-and-expanded-edition/9780465050659/) identifies the edition. Section labels like 2.4.1 are navigation aids for this guide, not page numbers or printed subsection IDs. Explanations, design cases, exercises, illustrations, and code are original to the companion.

## Use the reader

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/> for chapter and section links, full-text search, and highlighted source previews. The reader loads pinned CDN libraries. You can also open the [reading map](chapters/start.md), Markdown files, and labs directly.

## Try the Python and Rust examples

```sh
for lab in recovery mapping; do
  python3 "code/python/$lab.py" || exit 1
  rustc --edition=2021 -D warnings "code/rust/$lab.rs" -o "/tmp/design-$lab" || exit 1
  "/tmp/design-$lab" || exit 1
done
```

- [Make an edit recoverable](chapters/lab-recovery.md): check that preview, commit, discard, and undo are distinct.
- [Measure a keyboard mapping](chapters/lab-mapping.md): compare the shortest focus paths for competing control layouts.

The [MIT license](LICENSE) applies only to original material here.
