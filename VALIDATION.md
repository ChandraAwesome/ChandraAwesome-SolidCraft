# v0.5.2 validation

This update changes field titles and documentation only. Every input title ends in `?`, and every input retains its existing text description. All input keys, defaults, constraints, conditional visibility, section layout and guide selections are unchanged. Generator Wasm is byte-identical to v0.5.0. All 23 image-reference paths exist. Native package validation checks the manifest, assets and component. No new CAD behavior is introduced, so the v0.5.0 three-mode regression results remain applicable.

The question mark is literal text in the field title, not a new help-button widget. The host still supplies text tooltip rendering. Desktop appearance has not been verified by installing this update.
