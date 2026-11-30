# SPDX-FileCopyrightText: 2026 Ingo Ruhnke <grumbel@gmail.com>
# SPDX-License-Identifier: GPL-3.0-or-later
{
  description = "sqlite-peek - A fast SQLite overview CLI tool written in Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        commonRustArgs = {
          pname = "sqlite-peek";
          version = "0.1.0";
          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          # nixpkgs configures libsqlite3-sys to use pkg-config.
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = [ pkgs.sqlite ];
        };
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage (commonRustArgs // {
          meta = with pkgs.lib; {
            description = "Quick SQLite overview CLI tool";
            homepage = "https://github.com/Grumbel/sqlite-peek";
            license = licenses.gpl3Plus;
            mainProgram = "sqlite-peek";
          };
        });

        apps.default = flake-utils.lib.mkApp {
          drv = self.packages.${system}.default;
        };

        checks = {
          # Build + unit tests (buildRustPackage runs cargo test by default).
          package = self.packages.${system}.default;

          reuse = pkgs.runCommand "sqlite-peek-reuse-lint" {
            nativeBuildInputs = [ pkgs.reuse ];
          } ''
            cp -r ${./.} src
            chmod -R u+w src
            cd src
            reuse lint
            touch $out
          '';

          clippy = pkgs.rustPlatform.buildRustPackage (commonRustArgs // {
            pname = "sqlite-peek-clippy";
            nativeBuildInputs = commonRustArgs.nativeBuildInputs ++ [
              pkgs.clippy
            ];
            buildPhase = ''
              cargo clippy --all-targets -- --deny warnings
            '';
            # No installable artifact; succeed if clippy is clean.
            installPhase = "mkdir -p $out";
            doCheck = false;
          });

          fmt = pkgs.runCommand "sqlite-peek-fmt" {
            nativeBuildInputs = [ pkgs.rustfmt pkgs.cargo pkgs.rustc ];
          } ''
            cp -r ${./.} src
            chmod -R u+w src
            cd src
            cargo fmt --all -- --check
            touch $out
          '';
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            rust-analyzer
            sqlite
            pkg-config
            reuse
          ];
        };
      });
}
