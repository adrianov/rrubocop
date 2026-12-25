X = <<-sql
  SELECT 1
  sql
  ^^^ Naming/HeredocDelimiterCase: Use uppercase heredoc delimiters.
Y = <<~eos
  a
  eos
  ^^^ Naming/HeredocDelimiterCase: Use uppercase heredoc delimiters.
Z = <<-'Qt'
  a
  Qt
  ^^ Naming/HeredocDelimiterCase: Use uppercase heredoc delimiters.
W = <<~Mixed
  a
  Mixed
  ^^^^^ Naming/HeredocDelimiterCase: Use uppercase heredoc delimiters.
