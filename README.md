# C Projects

This repository documents my progress learning low-level languages C and Rust through a structured series of small, hands-on projects.
Each lesson is first completed in C, then re-solved as its Rust twin in `rust/`, so every concept is learned twice: once close to the metal, once under Rust's ownership rules.
I write, compile, test, and debug the programs myself while using guided explanations and code review to strengthen my understanding.

## Progress

| Lesson | Main concept                            | Project / focus                                         | Status C    | Status Rust  |
| ------ | --------------------------------------- | ------------------------------------------------------- | ----------- |--------------|
| 01     | Compilation, Make, and `main()`         | Hello World                                             | Completed   | Completed    |
| 02     | `argc`, `argv`, and loops               | Command-line arguments                                  | Completed   | Planned      |
| 03     | Variables, arithmetic, and conditionals | Simple calculator                                       | Completed   | Planned      |
| 04     | Loops                                   | Multiplication table                                    | Completed   | Planned      | 
| 05     | Functions                               | Refactor calculator                                     | Completed   | Planned      |
| 06     | Header files                            | Split project into modules                              | Completed   | Planned      | 
| 07     | Arrays and indexing                     | Bounds, loops, element count                            | Completed   | Planned      |
| 08     | Object sizes and `sizeof`               | Array sizing and object representation                  | Completed   | Planned      |
| 09     | Pointer fundamentals                    | Addresses, `&`, and `*`                                 | Completed   | Planned      |
| 10     | Arrays vs. pointers                     | Decay, function parameters, and `sizeof` differences    | Planned     | Planned      |
| 11     | Strings                                 | Character arrays, `'\0'`, `strlen()`, and tiny `echo`   | Planned     | Planned      |
| 12     | File I/O                                | Count lines in a file                                   | Planned     | Planned      |
| 13     | Structs                                 | Contact catalog                                         | Planned     | Planned      |
| 14     | Dynamic memory                          | Allocation and lifetime                                 | Planned     | Planned      |
| 15     | Memory addresses and offsets            | Hex addresses and byte offsets                          | Planned     | Planned      |
| 16     | Pointer arithmetic                      | Manual traversal                                        | Planned     | Planned      |
| 17     | Raw memory and buffers                  | Byte-buffer inspection                                  | Planned     | Planned      |
| 18     | Memory layout and padding               | Alignment and struct padding                            | Planned     | Planned      |
| 19     | Memory safety                           | Bounds, lifetime, and undefined behavior                | Planned     | Planned      |
| 20     | Binary file I/O                         | Read and inspect raw bytes                              | Planned     | Planned      |
| 21     | Combined fundamentals                   | Tiny Unix utility                                       | Planned     | Planned      |

The later memory-focused lessons build progressively from addresses and pointer fundamentals to offsets, pointer arithmetic, raw byte buffers, alignment, buffer layouts, allocation lifetime, and memory safety.
These lessons will explicitly distinguish defined behavior from implementation-defined, unspecified, and undefined behavior.

## Repository structure

Each numbered directory contains one C lesson and its source files. The `rust/` directory holds the Rust twins of the same lessons:

```text
.
├── 01-hello-world
├── 02-command-line-arguments
├── 03-simple-calculator
├── 04-loops
├── 05-functions
├── 06-header-files
├── 07-arrays
├── 08-object-sizes-and-sizeof
├── 09-pointer-fundamentals
├── docs
├── rust
│   └── lesson-01-hello-world
└── rust-toolchain.toml
```

Generated executables and build artifacts are excluded from version control.

```markdown
## Building and running

The C lessons require GCC and GNU Make. The Rust lessons require a Rust toolchain (rustup, with the version pinned in `rust-toolchain.toml`).

Build and run a C lesson:

```bash
make -C 01-hello-world
./01-hello-world/hello
```
## Repository structure Rust

├── 01-hello-world
...
├── 09-pointer-fundamentals
├── docs
├── rust
│   └── lesson-01-hello-world
└── rust-toolchain.toml
```

```
Building and Running in Rust
rustc run or cargo rin
```
```
## Development environment

* CentOS Stream 10
* GCC
* GNU Make
* * Rust toolchain via rustup
* Vim
* Git and GitHub
* Typst and Okular for documentation
```

The programs are compiled with:

```text
-Wall -Wextra -Wpedantic -g
```
Compiler warnings are treated as problems to investigate rather than noise to ignore.

## Learning approach

The repository follows an incremental approach:

## Documentation

A more detailed account of the learning process is maintained in Typst:

* [Learning journey PDF](docs/learning-journey.pdf)
* [Typst source](docs/learning-journey.typ)

1. Introduce one main concept at a time.
2. Write and test a small program.
3. Investigate compiler warnings and bugs.
4. Refactor only after the original version is understood.
5. Record meaningful progress with Git.

The goal is not merely to produce working programs, but to understand how C source code becomes a compiled executable, how the surrounding development toolchain fits together and if and how these can be reproduced in Rust.
