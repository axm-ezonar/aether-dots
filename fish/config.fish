set -g fish_greeting ""

if status is-interactive
    set -l theme_file "$HOME/.config/fish/theme.fish"
    if test -f "$theme_file"
        source "$theme_file"
    end

    if type -q starship
        starship init fish | source
    end

    abbr -a ll "ls -lah"
    abbr -a gs "git status -sb"
    abbr -a gd "git diff"
    abbr -a gl "git log --oneline -n 15"
    abbr -a ar "aether reload"
    abbr -a at "aether ipc theme"
end
