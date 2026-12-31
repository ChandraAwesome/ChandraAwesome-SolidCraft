# Spring Generator 0.5.2

A native SolidCraft plugin with three assembly types: **Spring only**, **Eye-to-eye hydraulic damper**, and **Eye-to-eye coilover**. Each generated assembly has one native **Stroke** slider. A coilover's rod, piston, upper eye, upper seat and spring move together.

[Download Spring Generator v0.5.2](downloads/spring-generator-0.5.2.zip)

## Animation previews

### Spring only

![Spring compressing and extending](docs/spring-animation.gif)

### Coilover

![Coilover compressing and extending](docs/coilover-animation.gif)

### Hydraulic damper

![Hydraulic damper compressing and extending](docs/damper-animation.gif)

## Install

In SolidCraft, choose **Preferences â†’ Plugins â†’ Install pluginâ€¦** and select `spring-generator-0.5.2.zip`. Replace the earlier Spring Generator version when prompted. Run **Spring Generator â†’ create** from the Plugins menu. No Rust installation is needed. The plugin requests only CAD commands, with no file, network or application-settings permissions. Existing generated models are unchanged.

## Question-mark text help

Every input label now ends with `?`. Its existing plain-language description remains available through SolidCraft's native text tooltip. The `?` is part of the label, not a separate clickable button. Image hover help awaits host support; the existing Picture guide remains available. `IMAGE-TOOLTIPS-FOR-DEVELOPERS.md` and `field-help-reference.json` document the requested future integration.

## Readable input guidance

Choose the assembly type, then open **Picture guide â€” choose an input**. Each picture explains one setting with a large diagram and very little text, designed at the host's 512-pixel display size. Select the exact input name to see its illustration; clear the chooser search box to restore the large picture. The guide is available before generating a preview and does not change geometry.

Every input also has a short explanation in its description, rendered by the host. Related fields are grouped into collapsible Setup, Spring geometry, Spring travel, Damper, Mounting eyes and Assembly controls sections. All sections start open. Irrelevant controls remain hidden for each assembly type.

This release contains 23 single-setting illustrations. The native picture chooser still controls the display size; this update does not add a maximize button or a pinned illustration beside the inputs. The existing full-size HTML guide remains available separately.

## Choose an assembly

| Type | Included geometry and controls |
|---|---|
| Spring only | Existing uniform/variable pitch spring, all previous spring settings and end references |
| Hydraulic damper | Hollow housing, sliding rod and piston, two bored eyes with bushings |
| Coilover | Hydraulic damper plus spring and two annular spring seats; all spring settings remain available |

Spring settings are mean diameter, wire diameter, 1â€“12 active turns, neutral/minimum/maximum seat height, uniform or variable pitch, pitch ratio, right/left winding, open/closed/closed-ground ends, and red/black/steel finish. Closed styles add two inactive end turns. Variable pitch is graded by full turn. Spring fields are hidden for the hydraulic-only option; damper fields are hidden for spring-only.

Damper settings are closed eye-to-eye length, rated stroke, housing diameter, rod diameter, eye outer diameter, pin bore diameter and eye width. Hydraulic-only also has a neutral-extension setting. Dimensions are millimetres.

For a coilover, **closed eye-to-eye length is the mounting-center distance at minimum spring height**. The spring height settings control the usable travel; rated damper stroke must cover that range. Neutral extension is determined by neutral spring height minus minimum spring height. The generator derives equal mounting offsets above and below the spring seats and checks that the housing, seats and eyes fit.

Default spring: mean diameter 50, wire 4, six active turns, closed-ground ends, seat heights 65 / 90 / 105. Default damper: closed eye length 115, rated stroke 40, body diameter 24, rod diameter 8, eye diameter 20, pin bore 8 and eye width 12. Default eye distances are **115 / 140 / 155 mm** at compressed / neutral / extended positions. Bushings extend 1 mm beyond each side of the mounting eyes.

## Attach and animate

Drive **`<name> / Stroke`**: zero is neutral, negative compresses and positive extends. Default limits are **âˆ’25 to +15 mm**. No separate Move command is needed. An attached mechanism can also drive the assembly through its own joints or joint-aware dragging.

For a damper or coilover, the **Bottom** and **Top** component origins are at the mounting-eye centers. Their **XZ planes** pass through the eyes, with their plane normals along the pin axes (Y); the travel axis is Z. In the original generated document, named **Bottom eye attachment** and **Top eye attachment** joint origins are also available. Spring seat points and seat planes remain separate references. Spring-only retains component origins at its seat centers, with XY seat planes.

When generating directly into a machine, turn **Ground bottom** off if the machine must locate both ends, then connect the two mounting references to its components. At least one connected machine part must be grounded. Use suitable external mounting joints for your machine; internal joints are already created.

For reuse, save a native **.sc** file and insert it as a **flexible subassembly with structure preserved**. Rigid insertion freezes its internal motion. The tested host retains the joints and synchronization links but does not carry the source's named construction datums or named joint-origin aliases into the receiving document. Use the inserted Bottom/Top component origins or their standard planes instead. Select the correct occurrence when inserting multiple copies.

```json
{"command":"component.insert_design","params":{"path":"Coilover-v03.sc","structure":true,"flexible":true}}
```

An inserted mounting reference can be selected as `{"occurrence":"Coilover / Top","plane":"XZ"}`. Aligned origin-plane joints used `flip: false` in the integration test. Set alignment to suit your actual mounting geometry.

The optional **Add a preview motion study** checkbox is retained. The supplied native samples are saved at neutral with their Stroke joints ready to drive; they do not require a study. STEP/STL exports do not retain the mechanism. Preserve a flexible link when reusing the native assembly.

## Checks and limitations

The generator checks dimensions and mechanical fit, then solves minimum, neutral, maximum and two intermediate positions and checks all generated bodies for interference. Failed or incomplete checks discard the generated assembly. The checks are sampled, not a continuous collision proof; check the surrounding machine after installation.

These are generic animation models, not manufacturer-specific or manufacturing-qualified shock absorbers. The damper has geometric piston travel but no fluid, seal-friction or damping-force simulation. The spring uses rigid half-coils and synchronized revolute joints; small seams and changes of apparent coil shape are inherent. Variable pitch does not simulate progressive spring force or coil contact. Spring-only and coilover retain the same spring-motion method.

To change dimensions, regenerate with the revised settings and a unique name. Editing defaults does not update existing assemblies.

## Source

`src/lib.rs` implements generation and validation; `plugin.json` defines the form and command allowlist. `VALIDATION.md` records the checks. Build using `build.ps1` with Rust, the `wasm32-unknown-unknown` target and `wasm-tools` installed. `Cargo.lock` pins dependencies. Third-party notices are included.

## Workshop listing

This repository includes `solidcraft-workshop.json` on `main`. The package and static gallery images use repository paths. Animated previews are attached to the `v0.5.2` release by GitHub Actions and referenced as release assets in the Workshop manifest. For an existing listing, use Workshop Refresh to load the updated gallery.

After the release succeeds, sign into [SolidCraft Workshop](https://workshop.solidcraft.io/publish), choose **List from GitHub**, enter `ChandraAwesome/ChandraAwesome-SolidCraft`, and run **Check** before listing it. The listing is not submitted automatically by this repository.

The minimum app version is conservatively set to 0.78.0, the local CLI version used for package validation. Requested additional Workshop permissions are empty: the plugin declares its normal CAD command allowlist, with no file, network, clock or settings grants.

## License

Original plugin code and guide illustrations are MIT licensed; see [LICENSE](LICENSE). Third-party components retain the licenses recorded in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [LICENSE-SolidCraft-MIT.txt](LICENSE-SolidCraft-MIT.txt).
