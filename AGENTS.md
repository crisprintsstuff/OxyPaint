# OxyPaint development

- Read CONTRIBUTING.md and docs/CLEAN_ROOM.md. Work on a focused branch from main and submit a PR. Never push directly to main. Explain why in each commit and sign off with `git commit -s`. Never attest on another person's behalf.
- Keep application code in safe Rust. Preserve headless graph evaluation, stroke replay, picking and export without eframe. Keep user data local. Preserve source meshes and existing files.
- Use public format references and original fixtures. Record provenance. Do not consult or adapt competing implementations, shaders, UI assets or presets.
- Add regression tests and update the README, roadmap and Unreleased changelog with behavior changes. Version project format changes and test migration. Run the locked checks in CONTRIBUTING.md. Exercise desktop changes, inspect screenshots and report exactly what was tested.
- Release work uses a separate PR and package rehearsal. Approval, merge, tagging and publishing belong to the maintainer unless explicitly authorized for that action. Never replace published assets or move tags.

## Suite workflow

Follow OxyBrush and OxyBrush-Beta for shared development rules. Use a short RFC for major design changes, add editor tests for interaction changes, and report timings for work on stroke and frame performance. Update shortcut help and roadmap status with feature changes.
Run CI on PRs. Keep full packaging limited to manual rehearsal and published GitHub Releases. Windows installer checks have their own path filter. Keep feature verification steps with the feature docs. Reserve version bumps, release notes and Flatpak release metadata for a dedicated release PR.
