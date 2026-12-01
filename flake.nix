{
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs = inputs: let
    system = "x86_64-linux";
    pkgs = import inputs.nixpkgs {inherit system;};
  in {
    devShells.${system}.default = pkgs.mkShell.override {stdenv = pkgs.libcxxStdenv;} {
      nativeBuildInputs = with pkgs; [
        rustup
        git
        pkg-config
        hyperfine
      ];
      buildInputs = with pkgs; [
        gcc
      ];
    };
  };
}
