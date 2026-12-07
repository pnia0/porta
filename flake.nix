{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            pkg-config
            clang
            cmake
          ];

          buildInputs = with pkgs; [
            cargo
            rustc
            rust-analyzer
            clippy

            wayland
            libxkbcommon
            vulkan-loader
            mesa
            fontconfig
            alsa-lib
            libxcb
            libx11
            libxcursor
            libxi
            libxrandr
            openssl
            zstd
          ];

          shellHook = ''
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [
              pkgs.wayland
              pkgs.libxkbcommon
              pkgs.vulkan-loader
              pkgs.mesa
              pkgs.fontconfig
              pkgs.alsa-lib
              pkgs.libxcb
              pkgs.libx11
              pkgs.libxcursor
              pkgs.libxi
              pkgs.libxrandr
              pkgs.openssl
              pkgs.zstd
            ]}";
            LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
          '';
          PORTA_CONFIG = "${./fixtures/config.toml}";
        };

        packages.default = pkgs.callPackage ./nix/package.nix { };
      }
    ) // {
      homeManagerModules.default = { lib, pkgs, ... }: {
        imports = [ ./nix/hm-module.nix ];
        programs.porta.package = lib.mkDefault self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      };
    };
}
