X = <<~END
  hi
  END
  ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.
Y = <<-EOS
  a
  EOS
  ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.
Z = <<~end
  a
  end
  ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.
E = <<~END
    ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.
END
