# The binary keeps no path into /nix/store: a generic loader and no rpath.
# Install it with autoPatchelfHook on NixOS.
{
  runCommand,
  patchelf,
  nukeReferences,
  herdr-core,
}:
runCommand "herdr-core-${herdr-core.version}-x86_64-linux-gnu.tar.gz"
  {
    nativeBuildInputs = [
      patchelf
      nukeReferences
    ];
  }
  ''
    mkdir stage
    install -m755 ${herdr-core}/bin/herdr-core stage/herdr-core
    install -m644 ${herdr-core}/share/licenses/herdr-core/* stage/
    install -m644 ${herdr-core}/share/skills/herdr-core/herdr-core/SKILL.md stage/
    patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 --remove-rpath stage/herdr-core
    # patchelf leaves the old strings behind as dead bytes; blank their hashes.
    nuke-refs stage/herdr-core
    if grep -a -o '/nix/store/[a-z0-9]\{32\}-[A-Za-z0-9.+_-]*' stage/herdr-core | grep -v '/nix/store/e\{32\}-'; then
      echo "the binary still names store paths" >&2
      exit 1
    fi
    tar --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -C stage -cf - . | gzip -n > $out
  ''
