+++
title = "Test: a long post with code"
date = 2026-12-05
summary = "A longer test post with headings, a list, a code block, a quote and a table, to see how a big post expands."
tags = ["test", "rust"]
draft = true
+++

This is a longer test post. Expanding it should push the posts below it well
down the page, and collapsing it should bring them back.

## Lists

- Breadboards
- Bare metal
- Backpropagation

1. Write the post
2. Preview it with `just serve`
3. Set `draft = false` and release

## Code

```rust
fn blink(led: &mut Led, times: u32) {
    for _ in 0..times {
        led.toggle();
        delay_ms(500);
    }
}
```

## A quote

> Simple things should be simple, complex things should be possible.

## A table

| Board  | Clock   | RAM    |
|--------|---------|--------|
| ESP32  | 240 MHz | 520 KB |
| RP2040 | 133 MHz | 264 KB |

## More text

Some more paragraphs to make this post long enough to scroll.

Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor
incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis
nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.

Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore
eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt
in culpa qui officia deserunt mollit anim id est laborum.
