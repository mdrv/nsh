---
title: This fork
description: "mdrv's fork of Native Shell: what it is, the three repositories that make up the session (engine, shell, timer), how they consume each other, and where this site's pages come from."
order: 10
---

# This fork

> [!CAUTION]
> **Personal fork, not for general use.** This is mdrv's private working
> copy of [Native Shell](https://github.com/longbridge/nsh) (upstream),
> maintained by and for mdrv. Development is heavily LLM-assisted and
> verified only against mdrv's own apps. No support, no stability
> guarantee, no release schedule. If you are not mdrv, use
> [upstream NSH](https://github.com/longbridge/nsh) —
> its site is [nsh.dev](https://nsh.dev), and everything under the
> Docs, Elements and API sections of this site is upstream's documentation.

## The stack

mdrv's desktop session is three repositories, each built on the one
before it:

| Repository                                                    | What it is                                                                                                                                          | Built on                                  |
| ------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| [mdrv/nsh](https://github.com/mdrv/nsh)                       | the engine: upstream NSH plus the fork's patches ([Engine additions](./engine.md))                                                                  | upstream at a release tag                 |
| [mdrv/mdrv-nsh-shell](https://github.com/mdrv/mdrv-nsh-shell) | the shell: the bar strip, the on-screen keyboard, the control card and the launcher ([The bar](./bar.md), [Configuring the bar](./bar-settings.md)) | the engine, at the commit `nsh.rev` names |
| [mdrv/mdrv-timer](https://github.com/mdrv/mdrv-timer)         | a full-screen countdown timer ([The timer](./timer.md))                                                                                             | the engine, at the commit `nsh.rev` names |

Packages for Arch and Arch Linux ARM come from a fourth repository,
[mdrv/alarm](https://github.com/mdrv/alarm), a personal pacman repo at
`https://mdrv.github.io/alarm/` fed by the shell's and the timer's releases.

## How the pieces consume each other

The apps never install the engine; they name it. Each app repo carries an
`nsh.rev` file — the commit of `mdrv/nsh` it builds against. Locally the
engine's checkout sits beside the app and is path-depended on; CI checks
out that commit and does the same. A release then says which commit it was
built against, and the app's release workflow re-runs the gate against
that commit before it publishes anything.

The engine cuts no tags of its own: `nsh.rev` names a commit and needs
none. `main` is the fork's only working branch; it is synced to upstream
at a release tag (the 2026-12-31 sync brought upstream v0.12.0).

## Where the docs live

Every page under **Fork** is plain Markdown at its own URL (append `.md`)
and listed in [llms.txt](/llms.txt), written to be read by an agent
straight. The content lives beside the code it describes:

- the engine pages (`fork/index.md`, `fork/engine.md`, `fork/maintainers.md`)
  in `mdrv/nsh`, under `website/fork/`;
- the shell pages (`fork/bar.md`, `fork/bar-settings.md`) in
  `mdrv-nsh-shell`, under `docs/`;
- the timer page (`fork/timer.md`) in `mdrv-timer`, under `docs/`.

A build of this site assembles the three: the engine's checkout plus the
shell's and timer's latest releases. [Maintainers](./maintainers.md) has
the mechanics.
