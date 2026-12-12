#!/bin/sh
# Starts @NAME@ in QEMU, from the folder this file is in. START-HERE.txt says what it is.
# It asks for no administrator rights. It installs, downloads and sends nothing. It writes only in
# this folder: in run/, and the record, @LOG@.
set -u

say() { printf '%s\n' "$@"; }
stop() {
    say "" "$@" "" "@NAME@ was not started."
    exit 1
}

window=yes
software=no
filled=no
for option in "$@"; do
    case $option in
    --headless) window=no ;;
    --software) software=yes ;;
    --full-screen) filled=yes ;;
    *)
        say "Usage: sh start.sh [--full-screen | --headless] [--software]" \
            "  --full-screen  on a Mac, over the whole screen; it first says how to leave" \
            "  --headless     without a window, for a computer you reach from another one" \
            "  --software     always with QEMU's software processor"
        stop "It does not know the option \"$option\"."
        ;;
    esac
done
if [ $filled = yes ] && [ $window = no ]; then
    stop "Please leave one out: --full-screen fills the screen, and --headless has no window."
fi

if [ "$(id -u)" = 0 ]; then
    stop "Please start this as an ordinary user, without sudo. It needs no administrator rights."
fi
CDPATH='' cd -- "$(dirname -- "$0")" || stop "Its own folder cannot be opened."

say "@NAME@ @VERSION@, a development snapshot" ""
cat <<'TEXT'
@LIMITS@
TEXT
say ""

# The whole package, as it was made?
[ -f MANIFEST.txt ] || stop \
    "The package's other files are not here. Unpack the whole ZIP file first, and start this from" \
    "the folder that comes out of it."
cat MANIFEST.txt >/dev/null 2>&1 || stop \
    "The files in this folder cannot be read. On a Mac it may be that macOS does not let Terminal read" \
    "this folder. Move it to your home folder, and start it there."
if command -v shasum >/dev/null 2>&1; then
    checked=$(shasum -a 256 -c MANIFEST.txt 2>/dev/null)
elif command -v sha256sum >/dev/null 2>&1; then
    checked=$(sha256sum -c MANIFEST.txt 2>/dev/null)
else
    say "This computer has no program that checks the package's files, so they were not checked."
fi || stop "These files are missing or damaged. Unpack the ZIP file again:" \
    "$(printf '%s\n' "$checked" | grep -v ': OK$')"

# What the machine writes goes into run/, and the package's own files never change.
if ! mkdir -p run 2>/dev/null || [ ! -w run ] || [ ! -w . ]; then
    stop "This folder cannot be written to. Move it to a place of your own, for example your" \
        "Documents, and start it there."
fi
other=$(cat run/process 2>/dev/null)
case $other in
'' | *[!0-9]*) ;;
*)
    if kill -0 "$other" 2>/dev/null; then
        stop "It is already running from this folder, as process $other. Close its window first." \
            "If it is not running, delete the folder run and start this again."
    fi
    ;;
esac
echo $$ >run/process
trap 'rm -f run/process' EXIT
trap 'exit 130' HUP INT TERM

# QEMU itself.
qemu=$(command -v qemu-system-x86_64)
if [ -z "$qemu" ]; then
    for folder in @FOLDERS@; do
        if [ -x "$folder/qemu-system-x86_64" ]; then
            qemu=$folder/qemu-system-x86_64
            break
        fi
    done
fi
[ -n "$qemu" ] || stop \
    "It needs QEMU, a free program that runs a computer inside yours, and cannot find it: there is" \
    "no qemu-system-x86_64 in your PATH, nor in @FOLDERS@." \
    "START-HERE.txt says how to get it."
version=$("$qemu" --version 2>/dev/null | sed -n 's/^QEMU emulator version \([0-9.]*\).*/\1/p')
[ -n "$version" ] || stop "$qemu does not say which version it is."

# QEMU's firmware, by the lists that come with it. QEMU's documents (docs/interop/firmware.json)
# say how to read them: the first one by its file's name that fits, where a folder that is later
# here goes before an earlier one, and an empty file hides the others of its name.
lists() {
    printf '%s\n' "$(dirname -- "$qemu")/../share/qemu/firmware" /usr/share/qemu/firmware \
        /etc/qemu/firmware "${XDG_CONFIG_HOME:-${HOME:-}/.config}/qemu/firmware"
}
# The code and the variables that a list names, on a line each, if it is a UEFI firmware for this
# machine that has no Secure Boot keys and needs no SMM.
named() {
    LC_ALL=C awk '
        { all = all " " $0 }
        function value(from, name) {
            if (!match(from, "\"" name "\"[ \t\r]*:[ \t\r]*\"")) return ""
            from = substr(from, RSTART + RLENGTH)
            return substr(from, 1, index(from, "\"") - 1)
        }
        function file(name,   at) {
            if (!match(all, "\"" name "\"[ \t\r]*:[ \t\r]*[{]")) return ""
            at = substr(all, RSTART + RLENGTH)
            at = substr(at, 1, index(at, "}"))
            name = value(at, "filename")
            return value(at, "format") == "raw" && name !~ /\\/ ? name : ""
        }
        END {
            if (all !~ /"uefi"/ || all !~ /"x86_64"/ || all !~ /"pc-q35-/) exit
            if (all ~ /"requires-smm"/ || all ~ /"enrolled-keys"/) exit
            if (value(all, "device") != "flash") exit
            if (value(all, "mode") != "" && value(all, "mode") != "split") exit
            if (file("executable") == "" || file("nvram-template") == "") exit
            print file("executable")
            print file("nvram-template")
        }' "$1"
}
firmware=$(
    lists | while IFS= read -r folder; do ls "$folder" 2>/dev/null; done | grep '\.json$' |
        LC_ALL=C sort -u | while IFS= read -r name; do
        list=$(lists | while IFS= read -r folder; do
            [ ! -e "$folder/$name" ] || printf '%s\n' "$folder/$name"
        done | tail -n 1)
        [ -s "$list" ] || continue
        files=$(named "$list")
        code=$(printf '%s\n' "$files" | sed -n 1p)
        variables=$(printf '%s\n' "$files" | sed -n 2p)
        if [ -r "$code" ] && [ -r "$variables" ]; then
            printf '%s\n' "$files"
            break
        fi
    done
)
[ -n "$firmware" ] || stop \
    "QEMU is here, but not its UEFI firmware for x86-64, which @NAME@ starts from. None of the" \
    "lists in these folders names one:" "$(lists)" \
    "START-HERE.txt says how to get it."
code=$(printf '%s\n' "$firmware" | sed -n 1p)
variables=$(printf '%s\n' "$firmware" | sed -n 2p)

# The processor: the computer's own where Linux lends it and it has what @NAME@ needs.
processor=software
if [ $software = no ] && [ "$(uname -sm)" = "Linux x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]
then
    flags=" $(sed -n 's/^flags[^:]*: //p' /proc/cpuinfo | sed -n 1p) "
    missing=
    for flag in @FLAGS@; do
        case $flags in
        *" $flag "*) ;;
        *) missing="$missing $flag" ;;
        esac
    done
    if [ -z "$missing" ]; then
        processor=kvm
    else
        say "Your computer's processor lacks what @NAME@ needs:$missing."
    fi
fi
if [ $processor = software ] && [ "${version%%.*}" -lt @X2APIC_SINCE@ ]; then
    # The other way out, where this computer has KVM and only this start did not use it.
    set -- "Please get a newer QEMU."
    if [ "$(uname -sm)" = "Linux x86_64" ] && [ -e /dev/kvm ] && [ -z "${missing:-}" ]; then
        group=$(ls -l /dev/kvm | awk '{ print $4 }')
        if [ $software = yes ]; then
            set -- "Please start this without --software, or get a newer QEMU."
        elif [ "$group" != root ]; then
            set -- "Please get a newer QEMU, or use your computer's own processor, through KVM. That is for" \
                "the members of its group $group: an administrator of this computer can add you to it," \
                "and you sign in again."
        fi
    fi
    stop "Your QEMU is $version. Its software processor has no x2APIC, which @NAME@ needs. The first" \
        "one that has it is QEMU @X2APIC_SINCE@.0." "$@"
fi

# The window that this QEMU has.
display=none
if [ $window = yes ]; then
    shown=$("$qemu" -display help 2>/dev/null)
    for kind in cocoa gtk sdl; do
        if printf '%s\n' "$shown" | grep -q "^$kind\$"; then
            display=$kind
            break
        fi
    done
    [ $display != none ] || stop \
        "This QEMU has no window of its own. On Ubuntu, the package qemu-system-gui adds it." \
        "Without a window: sh start.sh --headless"
fi
# The system draws no mouse pointer, and these two would hide the person's own while it is over the window.
pointer=
case $display in cocoa | sdl) pointer=,show-cursor=on ;; esac
# A Mac's window that fills the screen from the start. Nobody has seen GTK's or SDL's do so and come back.
size=
if [ $filled = yes ]; then
    [ $display = cocoa ] || stop \
        "Please start this without --full-screen, which has been tried only in QEMU's own window on a Mac."
    size=,zoom-to-fit=on,full-screen=on
    # Its lines have to be seen too.
    [ -t 0 ] && [ -t 1 ] ||
        stop "Please start this in Terminal: --full-screen waits until you press Enter there."
    # It hides this window, so how to leave comes first, with the time that a person needs to read it. Nothing of an
    # earlier start has been touched yet.
    not_started() {
        say "" "Stopped. @NAME@ was not started."
        exit 130
    }
    trap not_started HUP INT QUIT TERM
    say "" "In full screen, a Mac hides the window's buttons." \
        "To leave, press Command+Tab to come back to this window, and then Control+C." \
        "Press Enter, and it fills your screen. To stop now, press Control+C."
    # An input that ends without Enter is no Enter, and neither is a "no", or a line typed before the question.
    read -r answer && [ -z "$answer" ] || not_started
    trap 'exit 130' HUP INT QUIT TERM
fi

rm -f run/test-disk.img run/firmware-variables.fd
cp test-disk.img run/test-disk.img && cp "$variables" run/firmware-variables.fd &&
    chmod u+w run/test-disk.img run/firmware-variables.fd ||
    stop "The files that the machine writes to could not be copied into run/. Is the disk full?"
[ ! -f @LOG@ ] || mv -f @LOG@ @LOG_BEFORE@

# The machine. A comma inside a path is written twice for QEMU.
code=$(printf '%s\n' "$code" | sed 's/,/,,/g')
if [ $processor = kvm ]; then
    set -- \
@KVM@
else
    set -- \
@SOFTWARE@
fi
set -- "$@" \
@MACHINE@
    -display $display$pointer$size \
    -monitor none \
    -serial file:@LOG@
# The MiB of memory that this file gives the machine, after its -m, for a start that had too little (TASKS item 264).
given=
next=no
for argument in "$@"; do
    if [ $next = yes ]; then
        given=${argument%M}
        break
    fi
    [ "$argument" != -m ] || next=yes
done

say "QEMU: $version. @NAME@ was tested with @TESTED@."
if [ $processor = kvm ]; then
    say "Processor: this computer's own, through KVM."
else
    say "Processor: QEMU's software processor, which is much slower than your computer's own."
fi
recorded() { LC_ALL=C grep -q -F "$1" @LOG@ 2>/dev/null; }
finished() { recorded '@LAST_LINE@'; }
# Whether the record has a line after which neither the system nor its loader goes on: a refusal, a processor that lacks
# what the system needs, a fault in its own code, or a kernel that the loader refused (TASKS item 338).
stopped() { LC_ALL=C grep -q -F @STOP_LINES@ @LOG@ 2>/dev/null; }
# What the record says of a stop, on one row two spaces in, without the first word of its line, and cut to @FAULT_WIDTH@
# characters with "..." (TASKS item 338). "$1" is what the start file looked for, and "$2" which line to say:
#   line    the line that has "$1";
#   before  the last line before it that has "$3", which names an exception, where "$1" has only its registers;
#   fault   a fault's line, whose words Rust writes on the next line: those words first, if that line is not the
#           system's or its loader's own, and then the place, without its colon.
said() {
    LC_ALL=C awk -v from="$1" -v how="$2" -v named="${3:-}" -v width=@FAULT_WIDTH@ \
        -v kernel='@KERNEL_PREFIX@' -v loader='@LOADER_PREFIX@' '
        { sub(/\r$/, "") }
        next_one {
            if (index($0, kernel) != 1 && index($0, loader) != 1) words = $0
            exit
        }
        how == "before" && index($0, named) { last = $0 }
        (at = index($0, from)) {
            line = substr($0, at)
            if (how == "before" && last != "") line = last
            found = 1
            if (how != "panic") exit
            next_one = 1
        }
        END {
            if (!found) exit
            sub(/^[^:]*: /, "", line)
            if (how == "panic" && match(line, /^[a-z]+: panicked at /)) {
                what = substr(line, 1, index(line, ":") - 1)
                place = substr(line, RSTART + RLENGTH)
                sub(/:$/, "", place)
                line = words != "" ? what ": " words " (at " place ")" : what ": panicked at " place
            } else if (words != "") line = line " " words
            if (length(line) > width) line = substr(line, 1, width - 3) "..."
            print "  " line
        }' @LOG@
}
# The row that a start which ended early begins with: the caller's, unless it is the one that each reason's own rows say
# in their words.
lead() {
    if [ "$1" = "It ended before @NAME@ had finished." ]; then say ""; else say "" "$1"; fi
}
# Where this file was changed to give the machine other memory than it came with, and the manifest with it: how much,
# and that the start file gives what it came with (TASKS items 264 and 338).
given_row() {
    [ "$given" = @GIVEN_MIB@ ] ||
        say "It was started with $given MiB. The start file gives it @GIVEN_MIB@ MiB: start it again from the start file, unchanged."
}
# For whoever left a start that had not finished: whether something went wrong, and what to keep then.
unfinished() {
    ended="It ended before @NAME@ had finished."
    if recorded '@TIMER_WRONG@'; then
        # The system refused its timer, which a busy or slow computer can make it do (TASKS item 269). These rows take
        # the place of the three below, and the first of them begins as the start that ended early does.
        lead "$1"
        say "$ended Its record, @LOG@, says \"@TIMER_WORDS@\"." \
            "That can happen when your computer is slow or has too much else to do." \
            "Close other programs and try again: each start is a new one." \
            "If it happens again, please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    if recorded '@TOO_LITTLE@'; then
        # The system had too little memory for its checks, and said so last (TASKS item 264). These rows take the place
        # of the three below, as the timer's do. The figures are the record's.
        lead "$1"
        short=$(LC_ALL=C sed -n 's/^@TOO_LITTLE@\([0-9]*\) MiB free as the checks began, and they need \([0-9]*\) MiB.*$/\1 \2/p' @LOG@ | head -n 1)
        say "$ended Its record, @LOG@," \
            "says it had too little memory: ${short% *} MiB free as its checks began, where they need ${short#* } MiB."
        given_row
        return
    fi
    # The other lines after which the system or its loader stops, each with rows of its own in place of the three below
    # (TASKS item 338). The names, the words and the version are the record's and this computer's.
    if recorded '@BASELINE@'; then
        lead "$1"
        lacks=$(LC_ALL=C sed -n 's/^.*missing:\(.*\)@BASELINE@.*$/\1/p' @LOG@ | head -n 1)
        say "$ended Its record, @LOG@," "says the processor it was given lacks what @NAME@ needs:$lacks."
        if [ $processor = kvm ]; then
            say "That is your computer's own processor, through KVM. Start it again as before, with --software" \
                "after start.sh. If that ends so too, please keep @LOG@ and report it. START-HERE.txt says how."
        else
            say "It was given QEMU's software processor, which should have all that @NAME@" \
                "needs. Please keep @LOG@ and report it, with your QEMU's version, $version." \
                "START-HERE.txt says how."
        fi
        return
    fi
    if recorded '@REFUSED@'; then
        lead "$1"
        checks=$(LC_ALL=C sed -n 's/^.*@REFUSED@: \(.*\) failed; .*$/\1/p' @LOG@ | head -n 1)
        say "$ended Its record, @LOG@," "says what failed that it cannot go on without: $checks. So it stopped." \
            "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    if recorded '@PANIC@' || recorded '@EXCEPTION@'; then
        lead "$1"
        say "${ended%.}: it stopped on an error in its own" "code. Its record, @LOG@, says:"
        if recorded '@PANIC@'; then said '@PANIC@' panic; else said '@EXCEPTION@' before '@EXCEPTION_NAMED@'; fi
        say "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    # The memory map and the start-up information that the loader handed it, which it could not use.
    for line in @UNUSABLE@; do
        recorded "$line" || continue
        lead "$1"
        say "${ended%.}: it could not use what its loader" "handed it. Its record, @LOG@, says:"
        said "$line" line
        say "Please keep @LOG@ and report it, with your QEMU's version, $version. START-HERE.txt says how."
        given_row
        return
    done
    if recorded '@REJECTED@'; then
        lead "$1"
        say "It ended before @NAME@ had started: its loader refused the kernel" \
            "it was given. Unpack the ZIP file again." \
            "If it ends so again, please report it. START-HERE.txt says how."
        return
    fi
    if recorded '@LOADER_PANIC@'; then
        lead "$1"
        say "It ended before @NAME@ had started: its loader stopped on an error in its own" \
            "code. Its record, @LOG@, says:"
        said '@LOADER_PANIC@' panic
        say "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    if [ -n "${silent:-}" ]; then
        lead "$1"
        say "${ended%.}: nothing new came in its record," \
            "@LOG@, for @QUIET_WORDS@, so the start file ended it. Please keep @LOG@," \
            "which says how far it came, and try again: each start is a new one." \
            "If it happens again, please report it. START-HERE.txt says how."
        return
    fi
    # Ctrl+C without a window: the person chose to leave, and saw no dots or page to ask about.
    if [ "$1" = Stopped. ] && [ $window = no ]; then
        say "" "$1" "It had not finished. Its record, @LOG@, says how far it came."
        return
    fi
    say "" "$1" \
        "Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given way to small" \
        "technical lines? Then please keep @LOG@, which says how far it came, and try" \
        "again: each start is a new one."
}
if [ $filled = yes ]; then
    # How to leave was said before. Ctrl+C in this window is the way, and does what closing the machine's does:
    # the machine ends, and then comes its result, if it had one, or else what to do with the record. Ctrl+C reaches
    # QEMU too, or not, since a shell starts a program behind it without that signal. The same is true of Ctrl+\. So the
    # machine is asked to end here as well, and the record is whole only once it has.
    stopping=
    trap 'stopping=yes' HUP INT QUIT TERM
    "$qemu" "$@" 2>run/qemu-said.txt &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT QUIT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    while :; do
        wait $machine
        status=$?
        kill -0 $machine 2>/dev/null || break
    done
    # A second Ctrl+C does not take the result away.
    trap '' HUP INT QUIT TERM
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        status=0
    fi
elif [ $window = yes ]; then
    say "It is running in its own window. To leave, close that window."
    # It opens with the machine's screen of 1280 by 800 as it is. With zoom-to-fit=on alone it would open so
    # small that nobody can read it. On a Mac another start fills the screen. In GTK's window another size is
    # the person's to choose. SDL's has no way that we have seen work.
    case $display in
    cocoa)
        say "To see it fill your screen, close that window and start it again, with --full-screen after start.sh." \
            "Please do not click its green button: it does not make the page larger, and it hides the window's buttons."
        ;;
    gtk) say "To make it larger or smaller: press Ctrl, Alt and the plus or the minus key together." ;;
    esac
    # The machine's tablet keeps QEMU from taking the pointer. A Mac's title and SDL's speak of releasing it all the
    # same, and the keys are for a QEMU that does take it.
    keys="Ctrl, Alt and G"
    [ $display != cocoa ] || keys="Control, Option and G"
    say "Your mouse pointer can leave the window, whatever its title says. If not, press $keys together."
    "$qemu" "$@" 2>run/qemu-said.txt
    status=$?
else
    say "It is running without a window, and ends when it has finished or has stopped. To leave before, press Ctrl+C."
    # A signal that comes before the machine's number is known is acted on once it is, so that none
    # leaves QEMU running.
    stopping=
    trap 'stopping=yes' HUP INT TERM
    "$qemu" "$@" 2>run/qemu-said.txt &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    # The machine is ended here once the record has the system's last line, or @SETTLE@ seconds after a line after which
    # neither the system nor its loader goes on, so that what they write right after it is in the record too. A record
    # that has not grown for @QUIET@ seconds is of a start that is stuck, by START-HERE.txt's own rule, which nobody
    # can see here (TASKS item 338). Each round takes a second at least, so neither ends it sooner than its count says.
    status=
    since=0
    quiet=0
    size=
    silent=
    while [ -z "$stopping" ] && kill -0 $machine 2>/dev/null; do
        if finished; then
            status=0
        elif stopped; then
            since=$((since + 1))
            [ $since -le @SETTLE@ ] || status=0
        fi
        now=$(LC_ALL=C wc -c @LOG@ 2>/dev/null)
        if [ "$now" = "$size" ]; then quiet=$((quiet + 1)); else size=$now; quiet=0; fi
        [ $quiet -lt @QUIET@ ] || {
            silent=yes
            status=0
        }
        [ -z "$status" ] || break
        sleep 1
    done
    [ -z "$status" ] || kill $machine 2>/dev/null
    while :; do
        wait $machine
        ended_with=$?
        kill -0 $machine 2>/dev/null || break
    done
    # A second Ctrl+C does not take the result away.
    trap '' HUP INT TERM
    [ -n "$status" ] || status=$ended_with
    # Ctrl+C, as in a full screen: the result, if it had one, or else what to do with the record.
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        status=0
    fi
fi

if [ $status != 0 ]; then
    if grep -q "'fat'\|vvfat" run/qemu-said.txt; then
        say "" "This QEMU cannot show a folder as a disk, and @NAME@ needs that to start." \
            "Some Linux distributions leave it out. QEMU said:"
    else
        say "" "QEMU stopped with an error. It said:"
    fi
    cat run/qemu-said.txt
    say "" "@NAME@ was tested with QEMU @TESTED@. Yours is $version."
    exit 1
fi
if finished; then
    said_after() { LC_ALL=C sed -n "s/^$1//p" @LOG@ | tr -d '\r' | tail -n 1; }
    # The result is the last page's own sentence, which says whether a failure is expected. That is the system's
    # to say and not this file's: it knows more of the machine than the names of the checks.
    result=$(said_after '@RESULT@')
    verdict=$(said_after '@VERDICT@' | sed 's/ proofs / checks /')
    say "" "@NAME@ started, checked itself and finished. Its result:" "  ${result:-$verdict}"
    failed=${verdict#*; failed: }
    [ -z "$result" ] || [ "$failed" = "$verdict" ] || say "  FAILED: $failed"
    parts=$(said_after '@PARTS@')
    [ -z "$parts" ] || say "  Did not work, or was not tested: $parts"
    # The checks that could not be measured, which are not counted as passed (TASKS item 278).
    unmeasured=$(said_after '@UNMEASURED@')
    [ -z "$unmeasured" ] || say "  NOT MEASURED: $unmeasured" @UNMEASURED_SAY@
    # The kernel's timer came late, and it went on. That alone is no fault, and it is said only where the result says
    # that nothing else is one: not under a result that asks for a report, and not under one that is not whole.
    case $result in
    '@PASSED@' | *'@EXPECTED@')
        ! recorded '@LATE@' ||
            say "  Your computer was probably busy or slow, so some checks took longer. That is no fault."
        ;;
    esac
    say "The full record is in @LOG@, in this folder."
    exit 0
fi
unfinished "It ended before @NAME@ had finished."
[ $window = yes ] || exit 1
