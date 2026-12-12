# 08 Memory model

Status: Current

## Overview

Prion reclaims memory deterministically: the compiler computes release points from the block structure, and the runtime has no garbage collector, no reference counting, and no per-object counting. A block is the unit of memory — the heap values it owns (containers, strings) are handed back to the platform allocator as one unit at that block's release point.

The block is the unit of memory, but **the release point is not necessarily the block exit**. Temporaries created inside a loop that do not outlive the loop are released at the loop's back edge; the values of a called block are released as a unit after that block's last use. "A value lives as long as its block" is an upper bound, not what happens at every site.

There is no release statement for the programmer to write. The compiler computes the release points; what the programmer controls is **how blocks are drawn** and **where data flows**.

## When values are released

| Value | Release point |
|---|---|
| Heap values created in the block itself | At the block's exit |
| Heap values of another block | As a unit, after that block's last call or last read |
| Temporaries created inside a loop that do not outlive it | At the loop's back edge, each iteration |
| A string rebound inside a loop | The old buffer is freed before the new value is stored |
| A recursive tree the program constructed itself | The whole tree is released recursively when its root is dropped |
| Heap elements pushed into a container | Ownership moves to the container, which releases them by element type |

## What is conservatively skipped

The conservative direction is **release late rather than release twice**. The compiler skips early release in these cases, so the values live longer:

- When a block's calls and reads are spread across different branches (across basic blocks), the unit release is skipped and those values live until the block exits.
- When the body of a loop contains `return`, the whole loop is not reclaimed early.
- A binding whose name is a parameter, is a cross-block slot, or is still live outside the loop is not released early.
- An element pushed into a container is owned by the container and is not released separately at the loop's back edge.
- If a field of a recursive tree points at a node passed in or borrowed from outside, the whole type does not use recursive release — a small leak is preferred over a double free.
- Ownership is decided at compile time from the definitions inside the function; no cross-function alias analysis is performed.

## Containers and nesting

When a container is released, its elements are released one by one according to their type: string elements have their buffers freed, struct elements have their owned fields released, and an element that is itself a tree is released recursively.

A container cannot directly hold another container; to group nested collections, use a `map(str, list(int))` or a struct field.

Rebuilding a string repeatedly inside a block copies it each time: the peak stays bounded, but the time grows with the square of the length.

## Copying with take

`call val` references the freshest value. To obtain an independent copy, use `take`, which deep-copies the value as it is at that moment:

```prion
add val "a" list(int) = [1, 2, 3]
add val "b" list(int) = take val "a"
```

`take` applies to `val`; a function value holds no data and is not copied.

## unsafe blocks

Some capabilities are available only inside a block marked `unsafe`:

```prion
#: raw b unsafe
    ...
#: raw d
```

Inside such a block the raw address operations (`read_8` / `write_8` …), C interoperability (`str_to_c` / `str_from_c`) and `asm` are permitted. In an ordinary block these words are **blocked by the mode**; this is distinct from an undefined name.

## Cross-block access

A value in another block is read explicitly:

```prion
call #:tools val "constant"
```

Modules are described in [12](12-modules.md); statements in [03](03-statements.md).

## Not provided

- No garbage collector, and no reference counting.
- No release statement for the programmer to write, and no way to place a release point by hand.
- No region allocator or segment pool; generated code allocates and frees through the platform allocator directly.
- `release` mode performs no run-time checks at all — out-of-bounds and null accesses are not caught. Use `debug` mode while developing.
