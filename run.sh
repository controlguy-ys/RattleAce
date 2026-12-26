#!/bin/bash
# run.sh SCRIPT ARGS.. : runs a script of tools/ inside WSL
export MSYS_NO_PATHCONV=1
exec wsl.exe -d "${WSL_DISTRO:-Ubuntu-22.04}" -- bash "/mnt$(cd "$(dirname "$0")" && pwd)/tools/$1" "${@:2}"
