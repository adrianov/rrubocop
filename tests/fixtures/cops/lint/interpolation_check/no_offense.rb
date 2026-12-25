"something with #{interpolation} inside"
'plain string'
'escaped \#{x}'
a = "#{x}"
b = 'quoted "text"'
x = <<~HEREDOC
  hello #{world}
HEREDOC
y = <<~'RAW'
  no #{interp} here
RAW
"outer #{x}"
