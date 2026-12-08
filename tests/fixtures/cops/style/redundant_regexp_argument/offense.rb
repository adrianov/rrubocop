'foo'.split(/f/)
            ^^^ Style/RedundantRegexpArgument: Use string `'f'` as argument instead of regexp `/f/`.

'foo'.gsub(/\./, '')
           ^^^^ Style/RedundantRegexpArgument: Use string `'.'` as argument instead of regexp `/\./`.

'foo'.gsub(/\n/, '')
           ^^^^ Style/RedundantRegexpArgument: Use string `"\n"` as argument instead of regexp `/\n/`.
