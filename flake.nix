{
  description = "Order History - Next.js, Tauri and Rust development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; };
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              nodejs_22
              rustc
              rustfmt
              clippy
              cargo
              rust-analyzer
              pkg-config
            ];

            buildInputs = with pkgs; [
              dbus
              glib
              gtk3
              webkitgtk_4_1
              libsoup_3
              librsvg
              openssl
            ];

            shellHook = ''
              set -a source .env set +a
              echo "Order History development environment"
              echo "Node: $(node --version)"
              echo "Rust: $(rustc --version)"
              echo "D-Bus: $(pkg-config --modversion dbus-1)"
            '';
          };
        });
    };
}
