<h1 align="center">Keypirinha Portable - Portable Keystroke Launcher for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Keypirinha Portable - keystroke launcher, catalog indexing, plugin commands, portable profile</i></p>

<p align="center"><img src="./assets/cover.png" alt="Keypirinha Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://santiago-guo27.github.io/keypirinha-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend developer who has carried Keypirinha Portable on a USB stick and a synced folder for about four years, using it to jump between repos, open build scripts, and fire off the small commands that would otherwise mean five clicks.

## Opening question

> Q: What does your day to day use of Keypirinha Portable actually look like?

Answer:

Most mornings start with the launcher hotkey and a few letters. I type "gi" and the catalog hands me my git repos, pick one, and I am in a terminal there. The Add Catalog command does the boring part, keeping those folders indexed without me thinking about it.

## On the workflow

> Q: How do you start a new project in it?
​
Answer:

Before touching code I open the launcher, type "cat" and use Add Catalog on the new source directory. That one step makes every file in the project reachable by name. Then I drop a couple of custom hotkeys in the profile so the repeated open, build, and run actions are single keystrokes.

> Q: What does the middle of a session look like?

Answer:

It is all keystrokes. Type a filename fragment, hit enter, and the file opens in my editor. When I need a tool rather than a file, the same launcher searches plugin commands, so git operations and script runners show up alongside the catalog. I rarely leave the keyboard.

> Q: And how do you wrap up or hand work off?

Answer:

I keep the profile inside the portable folder, so the "handoff" is zipping that folder or syncing it. Before I close out I run a quick check in the launcher: config files, scripts, and the plugin set are all still there. Nothing installs to the host machine, which is the point.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Portable profile | best kept at defaults |
| Custom hotkeys | worth learning early |
| Plugin catalog | trim it, do not hoard |
| Catalog indexing | narrow folders, not whole drives |
| Launcher search | faster than any menu |
​
## Closing question

> Q: What would you tell someone starting with Keypirinha Portable today?

Answer:

Adopt one habit from day one: keep the profile folder inside the portable directory and put it under version control. Once your hotkeys and catalog sources live there, every machine you copy the folder to behaves the same, and you stop configuring and start using it.

## Notes

Keypirinha is a project of its respective authors, and Keypirinha Portable is an independent packaging of it. Windows is a trademark of Microsoft Corporation. This page is not affiliated with or endorsed by either party.

<!-- m:e391c0c556 -->
