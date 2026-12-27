{
  description = "JocKey - keystroke visualizer for Windows";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      target = "x86_64-pc-windows-gnu";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;
      rust = pkgs.rust-bin.stable.latest.default.override { targets = [ target ]; };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          rust
          mingw.stdenv.cc
          # tools/check-nfr.sh がソースを検査するため
          pkgs.ripgrep
          # tools/package-release.sh がリリースの zip を作るため
          pkgs.zip
          # tools/make-icons.sh でアイコンを作り直すため（ビルドには要らない）
          pkgs.imagemagick
          pkgs.librsvg
          pkgs.icoutils
        ];
        CARGO_BUILD_TARGET = target;
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc.targetPrefix}cc";
        # Rust std links libpthread.a statically on windows-gnu.
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
        # 配る exe にビルドした人のホームやリポジトリのパスを残さない（panic の場所の文字列など）
        shellHook = ''
          export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="$CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS --remap-path-prefix=$HOME=~ --remap-path-prefix=$PWD=jockey"
        '';
      };
    };
}
