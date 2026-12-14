{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  packages = with pkgs; [
    # Rust
    rustc
    cargo
    rustfmt
    clippy
    rust-analyzer
    rustPlatform.rustLibSrc

    # Native libraries
    pkg-config
    wayland
    wayland-protocols
    libxkbcommon
    libGL
  ];

  shellHook = ''
    export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath (with pkgs; [
      wayland
      libxkbcommon
      libGL
    ])}:$LD_LIBRARY_PATH"

    # Tell rust-analyzer where the standard library source lives.
    export RUST_SRC_PATH="${pkgs.rustPlatform.rustLibSrc}"
  '';
}