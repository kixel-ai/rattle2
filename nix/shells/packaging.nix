{ pkgs }:
{
  # `packaging/test.sh` makes and reads the packages and the Homebrew formula in this shell. `release.yml` gets the same nfpm.
  packaging = pkgs.mkShellNoCC {
    packages = [
      pkgs.dpkg
      pkgs.nfpm
      pkgs.python3
      pkgs.rpm
      pkgs.ruby
    ];
  };
}
