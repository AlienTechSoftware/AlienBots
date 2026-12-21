# AlienBots: architecture and security intent

## Purpose

This public repository is the open-source home for two Discord bot
configurations:

- **NoteBot** — NoteCraft community support.
- **PubBot** — PubCraft community support.

AliBot remains private in the `oci-vm` repository and is intentionally not
published here.

The repository contains reusable, non-secret configuration and documentation.
The private `oci-vm` repository remains the deployment source until the owner
explicitly changes that arrangement. The private copy is intentionally kept
during the transition so the public repository can be tested without risking
the working deployment.

## Repository boundaries

`NoteBot/` and `PubBot/` remain separate public bot directories. Each bot
has its own container, configuration, token, runtime state, logs, permissions,
and memory on the host.

`shared-public/` contains only material safe to publish and share between
NoteBot and PubBot: public support rules, skills, keywords, and curated public
knowledge.

Each bot's public avatar is kept with that bot at
`<Bot>/art/profile.png`. Avatar images are intentional repository assets and
must be included when publishing or deploying the bot configuration; they do
not contain credentials or runtime state.

Private shared material for AliBot and a future personal bot belongs in the
private host repository at `oci-vm/src/shared-private/`. It must not be copied
into this repository or mounted into NoteBot or PubBot.

## Deployment intent

The three bots may run on the same VM, but remain isolated as separate
containers and host directories:

```text
/srv/bots/notebot
/srv/bots/pubbot
/srv/bots/alibot
```

Public shared files may be mounted read-only into NoteBot and PubBot. Runtime
state and secrets must remain outside the public shared mount.

## Secrets

Never commit tokens, API keys, passwords, private keys, `.env` files, member
lists, personal profiles, server or channel IDs, host addresses, or runtime
state here. Public configuration may contain environment-variable references
such as `${GITHUB_TOKEN}`; it must not contain their values.

CI/CD credentials belong in the deployment repository's protected GitHub
Actions Secrets or another approved secret store. Workflows may pass secrets to
the deployment process, but must never print them, write them into tracked
files, or expose them in artifacts, logs, Discord messages, or issues.

Before publishing or pushing changes, inspect the diff and run a secret scan.
If a secret is ever committed, revoke and rotate it immediately; deleting the
file is not sufficient.

## Change process

1. Make reusable public changes here when they contain no private data.
2. Make deployment, private configuration, and host changes in `oci-vm`.
3. Validate configuration and tests in both repositories as applicable.
4. Review the complete diff for secret leakage and incorrect bot scope.
5. Obtain the owner's approval before committing, pushing, or deploying.

## Staged migration

Do not delete or replace the private bot copy yet. First prove that the public
repository builds, preserves avatars and shared assets, deploys to an isolated
test location, and can be rolled back. Keep the private copy as the fallback
until those checks pass in practice.

Only after the owner approves the cutover may the private duplicate be reduced
to a README pointing to this repository. That README should retain the
deployment and rollback instructions; it must not point agents at an untested
source of truth.
