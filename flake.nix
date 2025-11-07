{
  description = "A devShell example";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in
      {
        devShells.default =
          with pkgs;
          mkShell {
            buildInputs = [
              rustup
	      glfw
	      cmake
	      clang
	      wayland
              pkg-config
              rust-bin.stable.latest.default
            ];

            shellHook = '''';
	              LD_LIBRARY_PATH = "$NIX_LD_LIBRARY_PATH";
    LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";
          };
      }

    );


}
