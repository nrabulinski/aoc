{
  inputs = {
    aoc-utils.url = "github:nrabulinski/aoc-utils";
    nixpkgs.follows = "aoc-utils/nixpkgs";
    rust-overlay.follows = "aoc-utils/rust-overlay";
  };

  outputs = {
    nixpkgs,
    rust-overlay,
    aoc-utils,
    ...
  }: let
    forEachSystem = f:
      with nixpkgs.lib; let
        systems = ["x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin"];
      in
        genAttrs systems (system: f nixpkgs.legacyPackages.${system});
  in {
    devShells = forEachSystem (pkgs: let
      rust-pkgs = rust-overlay.overlays.default (pkgs // rust-pkgs) pkgs;
    in {
      default = pkgs.mkShell {
        packages =
          [
            (rust-pkgs.rust-bin.stable.latest.default.override {
              extensions = ["rust-src" "rust-analyzer"];
            })
            aoc-utils.packages.${pkgs.system}.aoc-cli
            pkgs.pkg-config
            pkgs.z3
          ]
          ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [pkgs.libiconv];
      };
    });

    formatter = forEachSystem (pkgs: pkgs.alejandra);
  };
}
