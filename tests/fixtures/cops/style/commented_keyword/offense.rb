class Foo # comment
          ^^^^^^^^^ Style/CommentedKeyword: Do not place comments on the same line as the `class` keyword.
  do_something
end # end if
    ^^^^^^^^^ Style/CommentedKeyword: Do not place comments on the same line as the `end` keyword.
module M # doc
         ^^^^^^ Style/CommentedKeyword: Do not place comments on the same line as the `module` keyword.
end
def m; end # trailing
           ^^^^^^^^^^ Style/CommentedKeyword: Do not place comments on the same line as the `def` keyword.
begin # note
      ^^^^^^ Style/CommentedKeyword: Do not place comments on the same line as the `begin` keyword.
  x
end
