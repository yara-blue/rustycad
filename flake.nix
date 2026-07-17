{
  description = "Write rust code that generates 3d models through openscad";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs = {
        nixpkgs.follows = "nixpkgs";
      };
    };
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
	  ...
    }:
    # TODO use flake parts?
    # https://nixos-and-flakes.thiscute.world/other-usage-of-flakes/outputs
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux.extend rust-overlay.overlays.default;
    in
    {
      devShells.x86_64-linux.default = (import ./devshell.nix) {
        pkgs = pkgs;
      };
    };
}
