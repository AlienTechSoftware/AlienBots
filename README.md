# AlienBots

<p align="center">
  <img src="NoteBot/art/profile.png" alt="NoteBot avatar" width="180">
  <img src="PubBot/art/profile.png" alt="PubBot avatar" width="180">
</p>

<p align="center"><strong>Two open Discord support bots for the AlienTech ecosystem.</strong><br>
NoteCraft support · PubCraft support</p>

<p align="center">
  <a href="https://github.com/AlienTechSoftware/AlienBots/actions/workflows/public-safety.yml"><img src="https://github.com/AlienTechSoftware/AlienBots/actions/workflows/public-safety.yml/badge.svg" alt="Public repository safety"></a>
  <a href="https://github.com/AlienTechSoftware/AlienBots/blob/main/docs/architecture-and-security.md">Security and architecture</a>
</p>

## Meet the bots

| Bot | Role | Start here |
|---|---|---|
| **NoteBot** | NoteCraft community support | [NoteBot](NoteBot/) · [avatar](NoteBot/art/profile.png) |
| **PubBot** | PubCraft community support | [PubBot](PubBot/) · [avatar](PubBot/art/profile.png) |

Each bot has its own container, persona, tools, configuration, permissions,
runtime state, and memory. They can share one VM while remaining isolated.

## What is shared

[`shared-public/`](shared-public/) contains reusable, publishable material for
NoteBot and PubBot: support rules, skills, keywords, acronyms, and curated
public knowledge.

Private shared material for AliBot and a future personal bot stays in the
private deployment repository at `oci-vm/src/shared-private/`.

## Repository layout

```text
AlienBots/
├── NoteBot/          # NoteCraft support bot
├── PubBot/           # PubCraft support bot
├── shared-public/    # Safe-to-publish NoteBot + PubBot assets
└── docs/             # Architecture, security, and migration intent
```

The runtime is Rust (`litebot-rs`). Each bot directory contains its own
`docker-compose.yml`, `hermes/` configuration, avatar, and version.

## Security and deployment

This repository is public. It contains no tokens, `.env` files, member lists,
server IDs, channel IDs, host addresses, or runtime state. Credentials belong
in protected deployment secrets, never in source control.

The private `oci-vm` repository remains the deployment source during the
staged migration. Read the [architecture and security intent](docs/architecture-and-security.md)
before changing the boundary or deployment process.

## Status

Early public configuration release. The public safety workflow validates JSON,
rejects secret-bearing filenames, and scans tracked text for common credential
patterns.
