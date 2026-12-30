# C ABI notes

Struct layouts, enums and every function signature are in `qvp.h`. Arrays are
returned through `(out, cap)` and the call returns the total count; strings through
`QvpStr {ptr, len}` valid until the next string-returning call on the same thread.
Use a page from one thread at a time. A call that takes a `const QvpPage*` can still update
the page's caches, such as the draw list, so two threads must not call into one page at
the same time. Different pages can be on different threads.
`qvp_alloc/qvp_dealloc` exist for hosts without `malloc` (wasm).

Each struct of options starts with `struct_size`. Zero the struct, set `struct_size` to its
`sizeof`, then set the fields that you use:

```c
QvpLayoutSpec spec = { .struct_size = sizeof spec, .viewport_w = 690, .viewport_h = 1100,
                       .line_spacing = 1, .reflow_fill = 255, .reflow_breaks = 255, .surah_header_frames = 1 };
```

The options are `QvpLayoutSpec`, `QvpHitOptions`, `QvpHighlightStyle`, `QvpTheme`,
`QvpDressSpec` and `QvpPassageSpec`. `qvp_zoom_spec` writes a `QvpLayoutSpec`, so set the
`struct_size` of its `out` before the call. The engine refuses a struct that is shorter than
its 1.0 size, and each function then does what its comment in `qvp.h` says. The wrappers set
the field for you.
