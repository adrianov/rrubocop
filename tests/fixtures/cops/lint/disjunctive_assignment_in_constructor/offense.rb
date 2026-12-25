class C
  def initialize
    @x ||= 1
       ^ Lint/DisjunctiveAssignmentInConstructor: Unnecessary disjunctive assignment. Use plain assignment.
  end
  def initialize2
    @q ||= 1
  end
end
def initialize
  @z ||= 3
     ^ Lint/DisjunctiveAssignmentInConstructor: Unnecessary disjunctive assignment. Use plain assignment.
end
class D
  def initialize
    @a ||= 1
       ^ Lint/DisjunctiveAssignmentInConstructor: Unnecessary disjunctive assignment. Use plain assignment.
    @b ||= 2
       ^ Lint/DisjunctiveAssignmentInConstructor: Unnecessary disjunctive assignment. Use plain assignment.
    do_stuff
    @c ||= 3
  end
end
