CONST ||= 1
      ^^ Lint/OrAssignmentToConstant: Avoid using or-assignment with constants.
API_KEY ||= 'x'
        ^^ Lint/OrAssignmentToConstant: Avoid using or-assignment with constants.
X::Y ||= 2
     ^^ Lint/OrAssignmentToConstant: Avoid using or-assignment with constants.
def f
  CONST ||= 1
        ^^ Lint/OrAssignmentToConstant: Avoid using or-assignment with constants.
end
