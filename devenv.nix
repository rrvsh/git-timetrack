{ pkgs, ... }:
{
  languages.rust = {
    enable = true;
    channel = "nightly";
  };
  packages = with pkgs; [
    pkg-config
    openssl
  ];
}
