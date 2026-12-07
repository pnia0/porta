{
  lib,
  rustPlatform,
  pkg-config,
  makeWrapper,

  libxkbcommon,
  libGL,
  vulkan-loader,
  wayland,
  mesa,
  fontconfig,
  alsa-lib,
  libxcb,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  openssl,
  zstd
}:
let
  runtimeLibs = [
    libxkbcommon
    libGL
    vulkan-loader
    wayland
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
in
  rustPlatform.buildRustPackage {
    pname = "porta";
    version = "0.1.0";

    src = ../.;
    cargoLock.lockFile = ../Cargo.lock;

    nativeBuildInputs = [
      pkg-config
      makeWrapper
    ];

    buildInputs = runtimeLibs;

    postInstall = ''
      wrapProgram "$out/bin/gporta" \
        --prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath runtimeLibs}"
    '';

    meta = with lib; {
      description = "Desktop rancher app";
      mainProgram = "porta";
    };
  }
