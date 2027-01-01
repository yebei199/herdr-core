# nixpkgs' own recipe for the same release, with this checkout's sources and a
# version of its own. Everything else (features, optimization, strip, build id)
# stays what nixpkgs builds.
{
  lib,
  runCommand,
  gitMinimal,
  curl,
  coreutils,
  libarchive,
  herdr-core,
  checkout,
}:
let
  release = lib.importJSON ./release.json;
  suffix = "-${toString release.build}";
in
assert lib.assertMsg (herdr-core.version == release.version)
  "nixpkgs has herdr-core ${herdr-core.version}, release.json says ${release.version}";
herdr-core.overrideAttrs (old: {
  version = "${release.version}${suffix}";
  # Ghostty comes from the release's own source; the build patches a copy of it.
  src = runCommand "source" { } ''
    cp -r ${checkout} $out
    chmod -R u+w $out
    rm -rf $out/vendor/ghostty
    cp -r ${herdr-core.src}/vendor/ghostty $out/vendor/ghostty
  '';
  # Cargo.lock and Ghostty are the release's, so its fetched dependencies fit.
  inherit (herdr-core) cargoDeps zigDeps;
  # crates/ghostty-vt/build.rs applies its patches with git.
  nativeBuildInputs = old.nativeBuildInputs ++ [ gitMinimal ];
  env = old.env // {
    HC_BUILD_SUFFIX = suffix;
  };
  # The archive leaves the store, so these are looked up on PATH as upstream does.
  postPatch = old.postPatch + ''
    substituteInPlace crates/herdr-core/src/releases.rs \
      --replace-fail '${lib.getExe curl}' curl \
      --replace-fail '${lib.getExe' coreutils "sha256sum"}' sha256sum \
      --replace-fail '${lib.getExe' libarchive "bsdtar"}' tar
  '';
})
