{
  lib,
  stdenv,
  src,
  hypokrates-unwrapped,
  rustPlatform,
  pnpm_12,
  pnpmConfigHook,
  nodejs_26,
  pkg-config,
  aws-lc,
  sqlcipher,
  openssl,
  pipewire,
  libpulseaudio,
  autoPatchelfHook,
  makeWrapper,
  electron_45,
  darwin,
}:

let
  pnpm = pnpm_12;
  electron = electron_45;
  web = hypokrates-unwrapped.overrideAttrs (old: {
    env = old.env // {
      HYPOKRATES_BUILD_FLAVOR = "stable";
    };
  });
in
stdenv.mkDerivation (finalAttrs: {
  pname = "hypokrates-desktop";
  inherit (hypokrates-unwrapped) version cargoDeps pnpmDeps;
  inherit src;

  __structuredAttrs = true;
  strictDeps = true;

  postPatch = lib.optionalString stdenv.hostPlatform.isDarwin ''
    # --deep does not exist in nixpkgs' codesign
    substituteInPlace electron/after-pack.mjs --replace-fail "'--deep', " ""
  '';

  nativeBuildInputs = [
    pnpm
    (pnpmConfigHook.override { inherit pnpm; })
    nodejs_26
    pkg-config
    rustPlatform.bindgenHook
    rustPlatform.rust.rustc
    rustPlatform.rust.cargo
    rustPlatform.cargoSetupHook
    makeWrapper
  ]
  ++ lib.optionals stdenv.hostPlatform.isDarwin [ darwin.sigtool ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [ autoPatchelfHook ];

  buildInputs = [
    aws-lc
    sqlcipher
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [
    openssl
    pipewire
    libpulseaudio
    stdenv.cc.cc.lib
  ];

  env = {
    ELECTRON_SKIP_BINARY_DOWNLOAD = "1";
    HYPOKRATES_BUILD_FLAVOR = "stable";
    VERSION = finalAttrs.version;
  };

  buildPhase = ''
    runHook preBuild

    cp -r --no-preserve=mode ${web} dist
    cp -r ${electron.dist} electron-dist
    chmod -R u+w electron-dist
    pnpm --dir electron package ${if stdenv.hostPlatform.isDarwin then "--mac" else "--linux"} --dir \
      -c.electronDist=$PWD/electron-dist \
      -c.electronVersion=${electron.version} \
      -c.extraMetadata.autoUpdate=false

    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
  ''
  + lib.optionalString stdenv.hostPlatform.isDarwin ''
    mkdir -p $out/Applications
    mv electron/release/mac*/Hypokrates.app $out/Applications

    codesign --force --sign - $out/Applications/Hypokrates.app

    makeWrapper $out/Applications/Hypokrates.app/Contents/MacOS/Hypokrates $out/bin/hypokrates
  ''
  + lib.optionalString stdenv.hostPlatform.isLinux ''
    mkdir -p $out/share/hypokrates
    cp -r electron/release/linux*-unpacked/resources/. $out/share/hypokrates
    echo nix > $out/share/hypokrates/package-type

    makeWrapper ${lib.getExe electron} $out/bin/hypokrates \
      --add-flags $out/share/hypokrates/app.asar \
      --set-default ELECTRON_FORCE_IS_PACKAGED 1

    install -Dm644 packaging/flatpak/io.github.licentiapoetica.hypokrates.desktop -t $out/share/applications
    for size in 32 64 128 256; do
      install -Dm644 packaging/flatpak/icons/''${size}x''${size}.png \
        $out/share/icons/hicolor/''${size}x''${size}/apps/io.github.licentiapoetica.hypokrates.png
    done
  ''
  + ''
    runHook postInstall
  '';

  dontStrip = stdenv.hostPlatform.isDarwin;

  meta = hypokrates-unwrapped.meta // {
    description = "Hypokrates desktop app, a Matrix client";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
      "aarch64-darwin"
    ];
    mainProgram = "hypokrates";
  };
})
