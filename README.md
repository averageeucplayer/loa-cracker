
# Loa Cracker

![rustc](https://img.shields.io/badge/rustc-1.94.0-blue.svg)
![CI](https://github.com/averageeucplayer/loa-cracker/actions/workflows/ci.yml/badge.svg)

**The simple binary analysis and patching tool for PE files.**

> _Are you a 🧑‍✈️ pilot who ended up in the 🚫 [Loa Logs](https://github.com/snoww/loa-logs) ban list?_
>
> _Or perhaps you're not a fan of the latest version slowly turning into_ ⚖️ `loa-tribunal` _or_ 👁️ `loa-big-brother`_?_
>
> _Don't worry! with this tool, all your worries will go away..._

## Why?

The tool was inspired by the community's desire to have control over their own DPS meter experience, without being subjected to arbitrary restrictions.

Since the game doesn't disclose its internal workings, and full reverse engineering would be prohibitively time-consuming, the pragmatic approach is to tweak the application to one's own discretion.

<img src="inspiration.png" alt="Inspiration" width="300" height="200">

## Quick start

```sh
# Grab some template first
# It will save it to the same directory as executable
cargo run templates disable-ban-list

# Run with config file
# By default --config-path is config.json
# I recommend dry run first to ensure it is not doing something silly!
# Binary is backed by default
loa-cracker run

# Dry run (preview changes only)
loa-cracker run --config --dry-run

# Tools
# Available tools for analysis
loa-cracker tool list
loa-cracker tool strings-in-rdata --input game.exe --output strings.txt
```

## And then what happens?

That depends on what you're trying to achieve. The first step is always analyzing the assembly and figuring out how to bend it to your will.

For some, that's already enough.

<img src="after_patch.png" alt="After patch" width="300" height="200">

## Architecture

The tool follows a linear pipeline from configuration to binary patching, where your JSON DSL is first compiled into an executable intermediate representation, then fed through an instruction cursor that navigates the binary's code section, evaluates each instruction against an AST of predicates (supporting AND, OR, and NOT logic), and finally applies the specified patches (NOP fills, byte fills, or byte replacements) to any matching locations — with built-in retry and repeat policies to handle multiple matches across the binary.

## Examples

See [src/templates.rs](src/templates.rs) for examples. More examples coming soon!