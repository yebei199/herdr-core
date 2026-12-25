{
  description = "A herdr-core release plus fixes still waiting upstream, for prebuilt release binaries";

  # The same revision the installing hosts use, so the compiler and libraries match nixpkgs' own build.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      herdr-core = pkgs.callPackage ./nix/package.nix { checkout = self; };
    in
    {
      packages.${system} = {
        inherit herdr-core;
        default = herdr-core;
        # What the release publishes: the same binary without store paths.
        tarball = pkgs.callPackage ./nix/tarball.nix { inherit herdr-core; };
      };
    };
}
