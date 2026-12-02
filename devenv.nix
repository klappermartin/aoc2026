{
  pkgs,
  inputs,
  ...
}:
let
  pkgs-unstable = import inputs.nixpkgs-unstable { system = pkgs.stdenv.system; };
in
{
  difftastic.enable = true;

  packages = [
    pkgs-unstable.aoc-cli
    pkgs-unstable.git
    pkgs-unstable.just
  ];

  languages.rust.enable = true;
}
