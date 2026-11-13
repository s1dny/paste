{
  description = "paste, built, and the NixOS module that runs it";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane/v0.24.0";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      inherit (pkgs) lib;
      craneLib = (crane.mkLib pkgs).overrideToolchain (
        pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml
      );
      args = {
        pname = "paste";
        version = "0.1.0";
        src = lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./src
            ./static
            ./assets
          ];
        };
        strictDeps = true;
        doCheck = false;
        cargoExtraArgs = "--locked";
      };
      # The binary, and the static files it serves from its working directory.
      paste = craneLib.buildPackage (
        args
        // {
          cargoArtifacts = craneLib.buildDepsOnly args;
          postInstall = ''
            mkdir -p $out/share/paste
            cp -R static $out/share/paste/static
          '';
          meta.mainProgram = "paste";
        }
      );
    in
    {
      packages.${system} = {
        inherit paste;
        default = paste;
      };

      nixosModules.default =
        { lib, pkgs, ... }:
        {
          imports = [ ./nix/module.nix ];
          services.paste.package = lib.mkDefault self.packages.${pkgs.stdenv.hostPlatform.system}.default;
        };
    };
}
