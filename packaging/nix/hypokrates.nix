{
  stdenv,
  hypokrates-unwrapped,
  conf ? { },
}:

stdenv.mkDerivation {
  pname = "hypokrates";
  inherit (hypokrates-unwrapped) version meta;

  passthru = {
    unwrapped = hypokrates-unwrapped;
    inherit conf;
  };

  dontUnpack = true;
  installPhase = ''
    runHook preInstall
    mkdir -p $out
    ln -s ${hypokrates-unwrapped}/* $out
    rm $out/config.json
    cp ${builtins.toFile "hypokrates-config.json" (builtins.toJSON conf)} $out/config.json
    runHook postInstall
  '';
}
