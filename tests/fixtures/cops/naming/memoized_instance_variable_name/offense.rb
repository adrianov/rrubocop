class A
  def foo
    @something ||= calculate_expensive_thing
    ^^^^^^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@something` does not match method name `foo`. Use `@foo` instead.
  end
  def bar
    return @somethin if defined?(@somethin)
           ^^^^^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@somethin` does not match method name `bar`. Use `@bar` instead.
                                 ^^^^^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@somethin` does not match method name `bar`. Use `@bar` instead.
    @somethin = calculate_expensive_thing
    ^^^^^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@somethin` does not match method name `bar`. Use `@bar` instead.
  end
  def baz
    @bazz ||= 1
    ^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@bazz` does not match method name `baz`. Use `@baz` instead.
  end
  define_method(:qux) do
    @quux ||= 4
    ^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@quux` does not match method name `qux`. Use `@qux` instead.
  end
end
