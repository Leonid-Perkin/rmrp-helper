# Graphite: visual design

Graphite is the user-approved direction for the next preview. It keeps the Rust
application and its existing data model; it does not change calculation rules.

- Dark background `#111419`, surface `#191D24`, controls `#252B34`,
  foreground `#F1F3F5`, accent `#E4BA6C`.
- Light companion theme uses a separate palette with a darker accent.
- Spacing and typography are centralized in `crates/rmrp-ui/src/theme.rs`.
- Wide layouts keep navigation, results and details. With less than 900 logical
  points or with F10 compact mode enabled, navigation uses the header and
  article details occupy the main pane instead of a floating window.
- Appearance settings stay accessible in compact mode. Document filters and
  organization shortcuts live with the search. Ctrl/Cmd+F focuses the search.
- Existing bookmark IDs, settings archives, templates and manually reviewed
  sanctions must remain compatible.

## Release checklist

- [ ] Rust fmt, clippy, tests and release build on all four CI targets.
- [ ] Verify ordinary and narrow layouts at 100%, 125%, 150% and 200% zoom;
      inspect actual screenshots for clipping and check keyboard navigation.
- [ ] Verify search, article detail, clipboard, calculator, favorites, binder,
      profiles and settings round trip; do not infer GUI coverage from build success.
- [ ] Verify Linux AppImage, Windows EXE and both macOS DMGs and SHA-256 files.
- [ ] Preserve the published 0.1.0 preview. Publish a new preview only after
      the completed design and release checks pass.
