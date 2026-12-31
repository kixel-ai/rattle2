{
  pkgs,
  lib,
  isLinux,
}:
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
// lib.optionalAttrs isLinux {
  # `apt-repo.yml` and `rpm-repo.yml` publish in this shell, and `infra/test.sh` tests them in it.
  repos = pkgs.mkShellNoCC {
    packages = [
      pkgs.apt
      pkgs.createrepo_c
      pkgs.dpkg
      pkgs.gnupg
      pkgs.nfpm
      pkgs.rclone
      pkgs.rpm
    ];
  };
}
