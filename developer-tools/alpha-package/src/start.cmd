@echo off
rem Starts @NAME@ in QEMU, from the folder this file is in. START-HERE.txt says what it is.
rem It asks for no administrator rights. It installs, downloads and sends nothing. It writes only in
rem this folder: in run\, and the record, @LOG@.
setlocal EnableExtensions DisableDelayedExpansion
set "system=%SystemRoot%\System32"

rem The two halves of a start without a window, which this file starts itself, below.
if "%~1"=="--the-machine" goto the_machine
if "%~1"=="--its-end" goto its_end

set "window=yes"
if "%~1"=="" goto known
if "%~1"=="--headless" if "%~2"=="" set "window=no" & goto known
if "%~1"=="--full-screen" goto no_full_screen
if "%~1"=="--headless" if "%~2"=="--full-screen" goto no_full_screen
echo Usage: start.cmd [--headless]
echo   --headless  without a window, for a computer you reach from another one
goto stopped
:no_full_screen
echo Please start this without --full-screen, which has been tried only on a Mac.
goto stopped
:known

cd /d "%~dp0" 2>nul && goto here
echo This folder has no drive letter. Copy it to a place of your own, for example your Documents,
echo and start it there.
goto stopped
:here
title @NAME@

echo @NAME@ @VERSION@, a development snapshot
echo(
@CMD_LIMITS@
echo(
"%system%\fltmc.exe" >nul 2>nul && echo You started this as an administrator. It does not need that, and is better started without.

rem What the machine writes goes into run\, and the package's own files never change.
mkdir run 2>nul
2>nul (echo this folder can be written to>run\writable)
if not exist run\writable goto unwritable
del run\writable

rem A start has run\process open for as long as it lasts, and so has its QEMU. Windows opens it for
rem writing once, so a second start from this folder ends here. Only what Windows says to that is
rem hidden. An error in the start is shown.
set "alone="
set "status=1"
set "interrupted="
3>&2 2>nul (
    9>run\process call :start 2>&3
)
if defined alone goto over
echo(
echo It is already running from this folder. Close its window first.
echo If you just ended it, wait a few seconds and try again.
goto stopped

:unwritable
echo(
echo This folder cannot be written to. Move it to a place of your own, for example your Documents,
echo and start it there.

:stopped
set "status=1"
echo(
echo @NAME@ was not started.
:over
if "%window%"=="yes" echo( & pause
exit /b %status%


rem ------------------------------------------------------------------------------------------------
:start
set "alone=yes"

rem The whole package, as it was made?
if exist MANIFEST.txt goto listed
echo The package's other files are not here. Unpack the whole ZIP file first, and start this from
echo the folder that comes out of it.
goto not_started
:listed
set "damaged="
for /f "usebackq eol=# tokens=1,*" %%h in ("MANIFEST.txt") do call :check "%%h" "%%i"
if defined damaged goto not_started

rem QEMU itself.
set "qemu="
for %%q in (qemu-system-x86_64.exe) do set "qemu=%%~$PATH:q"
if not defined qemu if exist "@CMD_FOLDER@\qemu-system-x86_64.exe" set "qemu=@CMD_FOLDER@\qemu-system-x86_64.exe"
if defined qemu goto found
echo(
echo It needs QEMU, a free program that runs a computer inside yours, and cannot find it: there is
echo no qemu-system-x86_64.exe in your PATH, nor in this folder:
echo   "@CMD_FOLDER@"
echo START-HERE.txt says how to get it.
goto not_started
:found
set "version="
for /f "tokens=4" %%v in ('^""%qemu%" --version^"') do if not defined version set "version=%%v"
if defined version goto versioned
echo(
echo This does not say which version of QEMU it is:
echo   "%qemu%"
goto not_started
:versioned
for /f "delims=." %%m in ("%version%") do set "major=%%m"
if %major% GEQ @X2APIC_SINCE@ goto new_enough
echo(
echo Your QEMU is %version%. Its software processor has no x2APIC, which @NAME@ needs. The first
echo one that has it is QEMU @X2APIC_SINCE@.0. Please get a newer QEMU.
goto not_started
:new_enough

rem QEMU's firmware: the files that QEMU itself comes with.
for %%q in ("%qemu%") do set "home=%%~dpq"
set "firmware="
if exist "%home%share\@CODE@" if exist "%home%share\@VARIABLES@" set "firmware=%home%share"
if defined firmware goto complete
echo(
echo QEMU is here, but not its UEFI firmware for x86-64, which @NAME@ starts from. This folder
echo does not have both @CODE@ and @VARIABLES@:
echo   "%home%share"
echo START-HERE.txt says how to get it.
goto not_started
:complete

rem The window that this QEMU has.
set "display=none"
if "%window%"=="no" goto shown
for %%k in (gtk sdl) do call :window %%k
if not "%display%"=="none" goto shown
echo(
echo This QEMU has no window of its own. Without a window: start.cmd --headless
goto not_started
:shown

del /f /q run\test-disk.img run\@OWN_VARIABLES@ run\status run\quiet run\asked 2>nul
copy /b /y @TEST_DISK@ run\@TEST_DISK@ >nul && copy /b /y "%firmware%\@VARIABLES@" run\@OWN_VARIABLES@ >nul && goto copied
echo(
echo The files that the machine writes to could not be copied into run\. Is the disk full?
goto not_started
:copied
"%system%\attrib.exe" -r run\@OWN_VARIABLES@
if exist @LOG@ move /y @LOG@ @LOG_BEFORE@ >nul

rem The machine. A comma inside a path is written twice for QEMU.
set "code=%firmware%\@CODE@"
set "code=%code:,=,,%"
set machine=^
@CMD_MACHINE@

echo QEMU: %version%. @NAME@ was tested with @TESTED@.
echo Processor: QEMU's software processor, which is much slower than your computer's own.
if "%window%"=="no" goto without_a_window
echo It is running in its own window. To leave, close that window.
rem It opens with the machine's screen of 1280 by 800 as it is. With zoom-to-fit=on it would open so
rem small that nobody can read it, so the way to another size is the person's. SDL's window has none
rem that we have seen work.
if "%display%"=="gtk" echo To make it larger or smaller: press Ctrl, Alt and the plus or the minus key together.
rem The machine's tablet keeps QEMU from taking the pointer. SDL's title speaks of releasing it all the
rem same, and the keys are for a QEMU that does take it.
echo Your mouse pointer can leave the window, whatever its title says. If not, press Ctrl, Alt and G together.
rem The system draws no mouse pointer, and SDL would hide the person's own while it is over the window.
if "%display%"=="sdl" set "display=sdl,show-cursor=on"
"%qemu%" %machine% -display %display% -monitor none -serial file:@LOG@ 2>run\qemu-said.txt
set "ended=%errorlevel%"
goto ended
:without_a_window
echo It is running without a window, and ends when it has finished or has stopped. To leave before, press Ctrl+C.
.\start.cmd --its-end | .\start.cmd --the-machine
set "ended=1"
for /f %%s in (run\status) do set "ended=%%s"
rem QEMU ended without the other half's word: without a window, that is Ctrl+C (TASKS item 338).
if "%ended%"=="0" if not exist run\asked set "interrupted=yes"
:ended

if "%ended%"=="0" goto finished
echo(
echo QEMU stopped with an error. It said:
type run\qemu-said.txt
echo(
echo @NAME@ was tested with QEMU @TESTED@. Yours is %version%.
exit /b
:finished
"%system%\findstr.exe" /l /c:"@LAST_LINE@" @LOG@ >nul 2>nul || goto early
rem The result is the last page's own sentence, which says whether a failure is expected. That is the
rem system's to say and not this file's: it knows more of the machine than the names of the checks.
set "result="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@RESULT@" @LOG@^"') do set "result=%%r"
set "verdict="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@VERDICT@" @LOG@^"') do set "verdict=%%r"
set "verdict=%verdict:~@VERDICT_LENGTH@%"
set "verdict=%verdict: proofs = checks %"
echo(
echo @NAME@ started, checked itself and finished. Its result:
if defined result goto its_own
echo   %verdict%
goto judged
:its_own
echo   %result:~@RESULT_LENGTH@%
set "failed=%verdict:*; failed: =%"
if not "%failed%"=="%verdict%" echo   FAILED: %failed%
:judged
set "parts="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@PARTS@" @LOG@^"') do set "parts=%%r"
if defined parts echo   Did not work, or was not tested: %parts:~@PARTS_LENGTH@%
rem The checks that could not be measured, which are not counted as passed (TASKS item 278).
set "unmeasured="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@UNMEASURED@" @LOG@^"') do set "unmeasured=%%r"
if not defined unmeasured goto measured
echo   NOT MEASURED: %unmeasured:~@UNMEASURED_LENGTH@%
@CMD_UNMEASURED@
:measured
rem The kernel's timer came late, and it went on. That alone is no fault, and it is said only where the
rem result says that nothing else is one: not under a result that asks for a report, and not under one
rem that is not whole. What ends as below has nothing left once all up to there is taken away.
if not defined result goto told
if "%result:*@EXPECTED@=%"=="" goto late
if not "%result:~@RESULT_LENGTH@%"=="@PASSED@" goto told
:late
"%system%\findstr.exe" /l /c:"@LATE@" @LOG@ >nul 2>nul && echo   Your computer was probably busy or slow, so some checks took longer. That is no fault.
:told
echo The full record is in @LOG@, in this folder.
set "status=0"
exit /b
:early
rem After Ctrl+C without a window, "Stopped." comes first, and the status is 130, as start.sh's (TASKS item 338).
if defined interrupted set "status=130"
if defined interrupted echo(
if defined interrupted echo Stopped.
"%system%\findstr.exe" /l /c:"@TIMER_WRONG@" @LOG@ >nul 2>nul && goto refused_timer
"%system%\findstr.exe" /b /l /c:"@TOO_LITTLE@" @LOG@ >nul 2>nul && goto too_little
rem The other lines after which the system or its loader stops, each with rows of its own (TASKS item 338).
"%system%\findstr.exe" /l /c:"@BASELINE@" @LOG@ >nul 2>nul && goto below
"%system%\findstr.exe" /l /c:"@REFUSED@" @LOG@ >nul 2>nul && goto refused
"%system%\findstr.exe" /l /c:"@PANIC@" @LOG@ >nul 2>nul && goto panicked
"%system%\findstr.exe" /l /c:"@EXCEPTION@" @LOG@ >nul 2>nul && goto excepted
"%system%\findstr.exe" /l @CMD_UNUSABLE@ @LOG@ >nul 2>nul && goto unusable
"%system%\findstr.exe" /l /c:"@REJECTED@" @LOG@ >nul 2>nul && goto rejected
"%system%\findstr.exe" /l /c:"@LOADER_PANIC@" @LOG@ >nul 2>nul && goto loader_panicked
if exist run\quiet goto quiet
if defined interrupted goto stopped_early
echo(
echo It ended before @NAME@ had finished.
echo Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given way to small
echo technical lines? Then please keep @LOG@, which says how far it came, and try
echo again: each start is a new one.
if "%window%"=="yes" set "status=0"
exit /b
:stopped_early
echo It had not finished. Its record, @LOG@, says how far it came.
exit /b
rem The processor lacks what the system needs: its names, from the record.
:below
call :line "@BASELINE@"
set "lacks=%line:*missing:=%"
call :strip_end lacks "@BASELINE@"
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record, @LOG@,
setlocal EnableDelayedExpansion
echo says the processor it was given lacks what @NAME@ needs:!lacks!.
endlocal
echo It was given QEMU's software processor, which should have all that @NAME@
echo needs. Please keep @LOG@ and report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
goto told_early
:refused
call :line "@REFUSED@"
set "checks=%line:*@REFUSED@: =%"
call :strip_end checks " failed; "
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record, @LOG@,
setlocal EnableDelayedExpansion
echo says what failed that it cannot go on without: !checks!. So it stopped.
endlocal
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:panicked
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it stopped on an error in its own
echo code. Its record, @LOG@, says:
call :panic_row "@PANIC@"
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:excepted
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it stopped on an error in its own
echo code. Its record, @LOG@, says:
call :named_exception
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:unusable
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l @CMD_UNUSABLE@ @LOG@^"') do if not defined line set "line=%%r"
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it could not use what its loader
echo handed it. Its record, @LOG@, says:
call :row
echo Please keep @LOG@ and report it, with your QEMU's version, %version%. START-HERE.txt says how.
call :given_row
goto told_early
:rejected
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader refused the kernel
echo it was given. Unpack the ZIP file again.
echo If it ends so again, please report it. START-HERE.txt says how.
goto told_early
:loader_panicked
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader stopped on an error in its own
echo code. Its record, @LOG@, says:
call :panic_row "@LOADER_PANIC@"
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:quiet
if not defined interrupted echo(
echo It ended before @NAME@ had finished: nothing new came in its record,
echo @LOG@, for @QUIET_WORDS@, so the start file ended it. Please keep @LOG@,
echo which says how far it came, and try again: each start is a new one.
echo If it happens again, please report it. START-HERE.txt says how.
:told_early
if "%window%"=="yes" set "status=0"
exit /b
rem The system refused its timer, which a busy or slow computer can make it do (TASKS item 269).
:refused_timer
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record, @LOG@, says "@TIMER_WORDS@".
echo That can happen when your computer is slow or has too much else to do.
echo Close other programs and try again: each start is a new one.
echo If it happens again, please keep @LOG@ and report it. START-HERE.txt says how.
if "%window%"=="yes" set "status=0"
exit /b
rem The system had too little memory for its checks, and said so last (TASKS item 264). The figures are the record's,
rem and the memory this file gives the machine is its own line that begins with -m.
:too_little
set "short="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@TOO_LITTLE@" @LOG@^"') do if not defined short set "short=%%r"
set "short=%short:~@TOO_LITTLE_LENGTH@%"
for /f "tokens=1" %%f in ("%short%") do set "free=%%f"
set "need=%short:*they need =%"
for /f "tokens=1" %%n in ("%need%") do set "need=%%n"
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record, @LOG@,
echo says it had too little memory: %free% MiB free as its checks began, where they need %need% MiB.
call :given_row
if "%window%"=="yes" set "status=0"
exit /b

rem Where this file was changed to give the machine other memory than it came with, and the manifest with it: how much,
rem and that the start file gives what it came with (TASKS items 264 and 338). Its own line that begins with -m says it.
:given_row
set "given="
for /f "tokens=2" %%m in ('^""%system%\findstr.exe" /b /l /c:" -m " "%~f0"^"') do if not defined given set "given=%%m"
if defined given set "given=%given:M=%"
if not "%given%"=="@GIVEN_MIB@" echo It was started with %given% MiB. The start file gives it @GIVEN_MIB@ MiB: start it again from the start file, unchanged.
exit /b

rem The first line of the record that has %1, in line.
:line
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l /c:%1 @LOG@^"') do if not defined line set "line=%%r"
exit /b

rem The variable %1 without the first %2 in it and all that follows: %2 becomes a mark that the record's lines do
rem not have, and what comes before the first mark is kept.
:strip_end
setlocal EnableDelayedExpansion
set "value=!%1!"
set "value=!value:%~2=`!"
rem The loop's value is put in as cmd.exe reads the line, before endlocal runs, so it reaches the caller.
for /f "delims=`" %%c in ("!value!") do endlocal & set "%1=%%c" & exit /b
endlocal
exit /b

rem What the record says of a stop, on one row two spaces in, without the first word of its line, and cut to
rem @FAULT_WIDTH@ characters with "..." (TASKS item 338): the variable line.
:row
setlocal EnableDelayedExpansion
set "said=!line:*: =!"
if not "!said:~@FAULT_WIDTH@!"=="" set "said=!said:~0,@FAULT_CUT@!..."
echo(  !said!
endlocal
exit /b

rem A fault's line, the first that has %1, and its words, which Rust writes on the next line: the words first, if
rem that line is not the system's or its loader's own, and then the place, without its colon, on one row.
:panic_row
set "line="
set "at="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /l /c:%1 @LOG@^"') do if not defined at set "at=%%a" & set "line=%%b"
rem The line after it, by its number among all of the record's lines, the empty ones too: every line is one that
rem does not have two backquotes.
set /a next=at+1 >nul
set "words="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /v /l /c:"``" @LOG@^"') do if "%%a"=="%next%" set "words=%%b"
setlocal EnableDelayedExpansion
set "head=!line:*%~1=!"
if "!head:~0,1!"==" " set "head=!head:~1!"
set "said=panic: !head!"
if "!words:~0,@KERNEL_PREFIX_LENGTH@!"=="@KERNEL_PREFIX@" set "words="
if "!words:~0,@LOADER_PREFIX_LENGTH@!"=="@LOADER_PREFIX@" set "words="
if not "!head:~0,12!"=="panicked at " goto panic_said
set "place=!head:~12!"
if "!place:~-1!"==":" set "place=!place:~0,-1!"
if defined words (set "said=panic: !words! (at !place!)") else set "said=panic: panicked at !place!"
:panic_said
if not "!said:~@FAULT_WIDTH@!"=="" set "said=!said:~0,@FAULT_CUT@!..."
echo(  !said!
endlocal
exit /b

rem An exception's report: its line that names it is the last of the record's that begin so.
:named_exception
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l /c:"@EXCEPTION_NAMED@" @LOG@^"') do set "line=%%r"
goto row

:not_started
echo(
echo @NAME@ was not started.
exit /b


rem One file of the manifest: its SHA-256, and its name.
:check
set "file=%~2"
set "file=%file:/=\%"
set "sum="
for /f "skip=1 delims=" %%s in ('^""%system%\certutil.exe" -hashfile "%file%" SHA256 2^>nul^"') do if not defined sum set "sum=%%s"
if not defined sum set "sum=none"
if /i "%sum: =%"=="%~1" exit /b
if not defined damaged echo( & echo These files are missing or damaged. Unpack the ZIP file again:
set "damaged=yes"
echo   %~2
exit /b

rem The first window of the two that this QEMU lists.
:window
if not "%display%"=="none" exit /b
"%qemu%" -display help 2>nul | "%system%\findstr.exe" /x /l /c:"%1" >nul && set "display=%1"
exit /b


rem Without a window, QEMU reads its commands from the other half, which says "quit" once the record
rem has its last line, @SETTLE@ seconds after a line after which neither the system nor its loader goes on, or once
rem the record has stayed the same for @QUIET@ seconds (TASKS item 338). It leaves run\asked when it says so, and
rem run\quiet for the last. The names below are the variables of the start above.
:the_machine
"%qemu%" %machine% -display none -monitor stdio -serial file:@LOG@ >nul 2>run\qemu-said.txt
(echo %errorlevel%)>run\status
exit /b
:its_end
set "since=0"
set "quiet=0"
set "size="
:its_end_again
if exist run\status exit /b
"%system%\findstr.exe" /l /c:"@LAST_LINE@" @LOG@ >nul 2>nul && goto asked
"%system%\findstr.exe" /l @CMD_STOP_LINES@ @LOG@ >nul 2>nul && set /a since+=1 >nul
if %since% gtr @SETTLE@ goto asked
set "now="
for %%f in (@LOG@) do set "now=%%~zf"
if "%now%"=="%size%" (set /a quiet+=1 >nul) else (set "size=%now%" & set "quiet=0")
if %quiet% geq @QUIET@ (echo quiet)>run\quiet& goto asked
rem A second, which nothing else counts where there is no keyboard.
"%system%\ping.exe" -n 2 127.0.0.1 >nul
goto its_end_again
:asked
(echo asked)>run\asked
echo quit
exit /b
