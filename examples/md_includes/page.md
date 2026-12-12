# Code that compiles

The code blocks on this page are not copied into it. Each is written as
```` ```rust file=PATH ````, and `ParseOptions::include` gives the text of the file,
which this example reads with `include_str!` and also compiles as a module. The code
you read is the code that runs: change a snippet and the page changes with it.

## A counter

```rust file=snippets/counter.rs
```

It runs right here:

<counter />

## A greeting

```rust file=snippets/greeting.rs
```

<greeting />

> [!NOTE]
> A path `include` does not know is an error from `Doc::parse`, with its line, so
> a renamed file fails the example's test instead of showing an empty block.
