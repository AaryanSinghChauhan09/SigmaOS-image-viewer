# AGENTS
No unsafe. GPL-3.0-or-later. SigmaOS identity. AAA tests. No secrets.

## Repository Skill

- Read `.agents/skills/sigmaos-image-viewer-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-image-viewer
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
