---
title: Maintainers
description: "The mechanics that keep mdrv's engine, shell and timer moving together: consuming the engine by rev, the release walk, upstream syncs, branch policy, and how this site builds and deploys."
order: 10
group: maintainers
---

# Maintainers

The mechanics behind the stack on [This fork](./index.md). The engine's
[MDRV.md](https://github.com/mdrv/nsh/blob/main/MDRV.md) is the
authority; this page is the working summary.

## Consuming the engine

An app never installs the engine; it names a commit and path-depends on
a checkout of it:

- `nsh.rev`, one line, names the commit of `mdrv/nsh` the app builds
  against.
- Locally the engine's checkout sits beside the app (`../nsh`) and the
  app's `Cargo.toml` path-depends on its crates.
- CI (and this site's build) checks out that commit beside the app and
  builds the same way.

The `nsh` CLI built from a checkout patches the workspaces it generates
to that checkout, so a generated app links the fork too. Nothing is
published to crates.io under the fork; an app built outside a checkout
of the fork takes upstream's crates.

Moving the pin: bump `nsh.rev` in its own commit when the fork moves
and the app wants it; the release workflow reads the file for its gate
and stamps the release notes with the commit.

## The release walk

Both app repos share the same shape (`justfile` recipes, `prek.toml`
hooks):

1. `just fmt`, then the gate: `just check` (format, shellcheck,
   version consistency) and `just test` (clippy plus the tests) — the
   same scripts CI runs, so a hook, a person and a workflow never
   drift apart.
2. `just bump X.Y.Z` — sets the version in every place the repo keeps
   one, and commits that.
3. `just tag` — an annotated tag at that commit.
4. `git push origin main --follow-tags`.

A `v*` tag runs the release workflow: a gate job first (pushing a tag
starts no local hook, so the workflow runs the same gate a push would),
then builds, then a publish job that creates the release with the
archives, checksums, and a note saying which `mdrv/nsh@<commit>` it was
built against. On Arch and Arch Linux ARM
the [mdrv/alarm](https://github.com/mdrv/alarm) pacman repo is fed from
the releases (dispatch "Update PKGBUILDs from Git Releases", then its
"Build Arch Repo" publishes the repo).

## Syncing with upstream

A sync happens in a worktree so the checkout the apps path-depend on
stays on the line until the checks pass:

```sh
git fetch upstream --tags
git worktree add -b sync-vX.Y.Z target/sync-vX.Y.Z main
git -C target/sync-vX.Y.Z merge --no-commit --no-ff vX.Y.Z
```

Check there, build on the real target, commit, fast-forward `main`.
A merge that is clean textually is not right: the fork checks its
patches by line after every sync (`survive.py`, out of tree) — what
the fork added since the merge-base must still be in the merged tree,
each loss re-homed, renumbered or explained. A grep for a patch's
symbol is not that check.

## Branch and workflow policy

`main` is the fork's only branch; it carries the patches and every
Linux/Android fix, synced to upstream at a release tag. Push to origin
only when work has soaked. The engine's fork keeps upstream's
`website/` and `docs/` in tree; the upstream CI workflows that need
runners or libraries the fork cannot provide (the three-hourly platform
crons, the packages, the publisher) are disabled — what remains is the
Changed paths helper, the pull-request CI, and this site's workflow.

## This site

One Astro site (upstream's `website/`, unmodified in shape) serving
from `https://mdrv.github.io/nsh/`:

- **Content lives with its code.** The engine's pages are
  `website/fork/*.md` in `mdrv/nsh`; the shell's and timer's pages are
  `docs/*.md` in their repos and are copied into `website/fork/` at
  build time, file name becoming the page's slug. Keep file names
  unique across the three repos.
- **The build** (`fork-site.yml` in `mdrv/nsh`) checks out the fork at
  `main` plus the shell's and timer's latest releases, builds with
  `PUBLIC_SITE_BASE=/nsh PUBLIC_FORK_SITE=1` and a footer stamp naming
  the three sources, and deploys with GitHub Pages' `deploy-pages`.
  Pages shows every page as Markdown at its URL plus `.md`, and
  [llms.txt](/llms.txt) lists the lot.
- **Triggers**: a manual dispatch, or a release — the shell's and
  timer's publish jobs ping the workflow through the `DOCS_DISPATCH`
  token when it is set on the repo. The engine's pages come from
  `main`; the shell's and timer's from their latest releases. An engine
  page goes live on the next site build; a shell or timer page at that
  repo's next release.
- **Patches to upstream's website**: the `fork` section
  (`docs-taxonomy.ts`, `content.config.ts`), the fork addresses
  (`site.ts`), the footer stamp and the home banner. Each is small and
  listed in MDRV.md's Patches; a sync re-checks them like any other
  patch.
