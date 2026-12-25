array.join('')
          ^^^^ Style/RedundantArgument: Argument '' is redundant because it is implied by default.
[1, 2, 3].join("")
              ^^^^ Style/RedundantArgument: Argument "" is redundant because it is implied by default.
array.sum(0)
         ^^^ Style/RedundantArgument: Argument 0 is redundant because it is implied by default.
exit(true)
    ^^^^^^ Style/RedundantArgument: Argument true is redundant because it is implied by default.
exit!(false)
     ^^^^^^^ Style/RedundantArgument: Argument false is redundant because it is implied by default.
string.split(" ")
            ^^^^^ Style/RedundantArgument: Argument " " is redundant because it is implied by default.
"first\nsecond".split(" ")
                     ^^^^^ Style/RedundantArgument: Argument " " is redundant because it is implied by default.
string.chomp("\n")
            ^^^^^^ Style/RedundantArgument: Argument "\n" is redundant because it is implied by default.
string.chomp!("\n")
             ^^^^^^ Style/RedundantArgument: Argument "\n" is redundant because it is implied by default.
arr.map { |x| x }.sum(0)
                     ^^^ Style/RedundantArgument: Argument 0 is redundant because it is implied by default.
x&.split(" ")
        ^^^^^ Style/RedundantArgument: Argument " " is redundant because it is implied by default.
