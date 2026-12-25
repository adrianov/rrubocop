foo = foo
^ Lint/SelfAssignment: Self-assignment detected.
Foo = Foo
^ Lint/SelfAssignment: Self-assignment detected.
hash['foo'] = hash['foo']
^ Lint/SelfAssignment: Self-assignment detected.
obj.attr = obj.attr
^ Lint/SelfAssignment: Self-assignment detected.
@a = @a
^ Lint/SelfAssignment: Self-assignment detected.
foo ||= foo
^ Lint/SelfAssignment: Self-assignment detected.
foo &&= foo
^ Lint/SelfAssignment: Self-assignment detected.
