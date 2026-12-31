$ErrorActionPreference = 'Stop'
# Requires Rust with wasm32-unknown-unknown, a working native linker, and wasm-tools.
# Run: rustup target add wasm32-unknown-unknown
Push-Location $PSScriptRoot
try {
    cargo build --release --target wasm32-unknown-unknown --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed' }
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    wasm-tools component new target/wasm32-unknown-unknown/release/spring_animation.wasm -o dist/spring-animation.wasm
    if ($LASTEXITCODE -ne 0) { throw 'Component conversion failed' }
    Copy-Item -LiteralPath plugin.json -Destination dist/plugin.json
    Copy-Item -LiteralPath README.md -Destination dist/README.md
    Copy-Item -LiteralPath THIRD_PARTY_NOTICES.md -DestinationPath dist/THIRD_PARTY_NOTICES.md
    New-Item -ItemType Directory -Force -Path dist/guides | Out-Null
    Copy-Item -Path guides/*.png -Destination dist/guides -Force
    Copy-Item -LiteralPath LICENSE -Destination dist/LICENSE
    Copy-Item -LiteralPath field-help-reference.json -Destination dist/field-help-reference.json
    Copy-Item -LiteralPath IMAGE-TOOLTIPS-FOR-DEVELOPERS.md -Destination dist/IMAGE-TOOLTIPS-FOR-DEVELOPERS.md
    Compress-Archive -Path dist/plugin.json,dist/spring-animation.wasm,dist/README.md,dist/THIRD_PARTY_NOTICES.md,dist/guides,dist/LICENSE,dist/field-help-reference.json,dist/IMAGE-TOOLTIPS-FOR-DEVELOPERS.md -DestinationPath spring-generator-0.5.2.zip -Force
} finally { Pop-Location }
