{
  lib,
  stdenv,
  src,
  rustPlatform,
  fetchPnpmDeps,
  pnpm_12,
  pnpmConfigHook,
  nodejs_26,
  hypokrates-wasm-bindgen-cli,
  binaryen,
  lld,
  llvmPackages,
}:

let
  pnpm = pnpm_12;
in
stdenv.mkDerivation (finalAttrs: {
  pname = "hypokrates-unwrapped";
  inherit (lib.importJSON ../../package.json) version;
  inherit src;

  __structuredAttrs = true;
  strictDeps = true;

  cargoDeps = rustPlatform.fetchCargoVendor {
    inherit (finalAttrs) src;
    hash = "sha256-imLkWlwr7Ud0iBQ/ZSfNH4wyOusqCF1JkvaGXbYJ3hw=";
  };

  pnpmDeps = fetchPnpmDeps {
    inherit (finalAttrs) pname version src;
    inherit pnpm;
    fetcherVersion = 4;
    hash = "sha256-hM8KQn96lPwkPKYnUjh7nvhNmRsmmGHDBx71geJhsY8=";
  };

  nativeBuildInputs = [
    pnpm
    (pnpmConfigHook.override { inherit pnpm; })
    nodejs_26
    hypokrates-wasm-bindgen-cli
    binaryen
    lld
    rustPlatform.rust.rustc
    rustPlatform.rust.cargo
    rustPlatform.cargoSetupHook
  ];

  env = {
    CC_wasm32_unknown_unknown = lib.getExe llvmPackages.clang-unwrapped;
    AR_wasm32_unknown_unknown = lib.getExe' llvmPackages.bintools-unwrapped "llvm-ar";
    HYPOKRATES_FOSS = "1";
    VITE_APP_VERSION = finalAttrs.version;
    VITE_BUILD_HASH = src.shortRev or src.dirtyShortRev or "";
  };

  buildPhase = ''
    runHook preBuild
    pnpm build
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    cp -r dist $out
    runHook postInstall
  '';

  meta = {
    description = "A Matrix client. Acta, non verba";
    homepage = "https://github.com/licentiapoetica/hypokrates";
    license = lib.licenses.agpl3Plus;
    maintainers = with lib.maintainers; [ quadradical ];
    platforms = lib.platforms.all;
  };
})
