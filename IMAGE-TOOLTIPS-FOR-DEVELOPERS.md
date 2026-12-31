# Image-tooltip request for SolidCraft developers

The Spring Generator plugin uses standard input-schema `title` and `description` properties. Version 0.5.2 appends a literal `?` to each field title and preserves its plain-text description. The question mark is label text, not a separate button or hover target; text tooltip behavior remains controlled by SolidCraft.

Requested host enhancement: render a dedicated focusable `?` help control next to each input. Hovering or keyboard focus should show the field's packaged illustration at up to 512 x 512 display pixels plus its description. Clicking should pin it open; Escape and a Close button should dismiss it. Keep the popup inside screen bounds and scale down only when necessary. This should work without triggering model generation or changing parameter values.

`field-help-reference.json` maps all 23 generator input keys to their existing text and packaged PNG images. This file is a reference for implementation, not a supported host configuration or a proposed finalized API name. The images are under `guides/`. All are local 512 x 512 PNGs. The host should validate asset paths and limits using its existing package-image rules.

Current plugin support uses native text descriptions and image choice controls. No undocumented image-tooltip annotations are included in the manifest. Once the host defines a supported field-image annotation, these mappings can be connected to it.
