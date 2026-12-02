{
  description = "Advent of Code 2026";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/release-26.11";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = f:
        nixpkgs.lib.genAttrs supportedSystems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs:
        let
          commonArgs = {
            pname = "advent-2026";
            version = "0.1.0";
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
          };
        in
        {
          default = pkgs.rustPlatform.buildRustPackage commonArgs;
          test-input = pkgs.rustPlatform.buildRustPackage (commonArgs // {
            buildFeatures = [ "test-input" ];
          });
        });

      devShells = forAllSystems (pkgs:
        let
          rustToolchain = pkgs.symlinkJoin {
            name = "rust-toolchain";
            paths = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              rust-analyzer
            ];
          };
        in
        {
          default = pkgs.mkShell {
            inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.default ];
            nativeBuildInputs = [ rustToolchain ];
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          };
        });
    };
}
