'a,b,c'.split(/,/)
              ^^^^ Performance/RedundantSplitRegexpArgument: Use string as argument instead of regexp.

'a/ib'.split(/a\/ib/)
             ^^^^^^^ Performance/RedundantSplitRegexpArgument: Use string as argument instead of regexp.
