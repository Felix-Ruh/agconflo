-- Apply one edit, as `ask`'s form "edit" wrote it, by a command a tool step runs. The command
-- changes the file only if the text to find stands in it exactly once, and says what it did.
local ask = require('ask')
local M = {}

-- Perl, because every Debian image has it. No single quote may stand in this text: it is handed
-- to the shell inside single quotes.
local APPLY = [[
my ($path, $find, $put) = @ARGV;
sub stop { print "refused: $_[0]\n"; exit 3; }
if ($find eq "") {
  stop("the FIND part is empty, but $path exists; to change a file, FIND the lines to replace") if -e $path;
  my $dir = $path;
  if ($dir =~ s{/[^/]*$}{}) { system("mkdir", "-p", $dir) == 0 or stop("cannot make the folder $dir"); }
  open(my $out, ">", $path) or stop("cannot create $path: $!");
  print $out $put, "\n";
  close($out);
  print "applied: created $path\n";
  exit 0;
}
open(my $in, "<", $path) or stop("no such file: $path");
my $text = do { local $/; <$in> };
close($in);
my ($count, $at) = (0, 0);
while (($at = index($text, $find, $at)) >= 0) { $count++; $at += length($find); }
stop("the FIND text stands $count times in $path; it must stand there exactly once, copied character for character") if $count != 1;
my $where = index($text, $find);
my $length = length($find);
$length++ if $put eq "" and substr($text, $where + $length, 1) eq "\n";
substr($text, $where, $length) = $put;
open(my $out, ">", $path) or stop("cannot write $path: $!");
print $out $text;
close($out);
print "applied: changed $path\n";
exit 0;
]]

local function quoted(s)
  return "'" .. s:gsub("'", "'\\''") .. "'"
end
M.quoted = quoted

-- The command that applies `edit` in the project folder.
function M.command(edit)
  local path, find, put = ask.edit_parts(edit)
  if not path then
    return "echo 'refused: the edit could not be read'; exit 3"
  end
  return "cd project && perl -e " .. quoted(APPLY) .. " -- " .. quoted(path) .. " " .. quoted(find) .. " " .. quoted(put)
end

function M.path(edit)
  local path = ask.edit_parts(edit)
  return path or "?"
end

return M
