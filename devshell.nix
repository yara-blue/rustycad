{ pkgs }:
pkgs.mkShell {
  name = "rustycad";
  # Takes a derivation, adds the build dependencies from it
  buildInputs = [
  	pkgs.rust-bin.stable.latest.default
  ];
  # RUST_SRC_PATH = "${rustPlatform.rustLibSrc}";
  CARGO_TERM_COLOR = "always";
}
