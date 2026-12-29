{
  description = "A Blog";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = {
    nixpkgs,
    flake-utils,
    rust-overlay,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      in {
        formatter = pkgs.alejandra;

        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            rustToolchain
            leptosfmt
            cargo-watch
            miniserve
            tailwindcss_4
            pkg-config
            openssl
            just
            wget
            binaryen
          ];

          shellHook = ''
            mkdir -p out
            echo "Bienvenido al Blog."
            echo -e 'Puede usar los comandos:
              \x1b[93m#[Para compilar y ejecutar el servidor web local]\x1b[0m
                cargo watch -x run --shell "tailwindcss -i ./input.css -o ./out/output.css && cargo run" &
              \x1b[93m#[Para servir los archivos estáticos localmente]\x1b[0m
                miniserve out --index out/blog/index.html'
          '';
        };
      }
    );
}
