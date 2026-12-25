each { || do_something }
       ^^ Style/EmptyBlockParameter: Omit pipes for the empty block parameters.
each do ||
        ^^ Style/EmptyBlockParameter: Omit pipes for the empty block parameters.
  do_something
end
