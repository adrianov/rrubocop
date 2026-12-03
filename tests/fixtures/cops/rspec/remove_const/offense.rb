before do
  Object.send(:remove_const, :SomeConstant)
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/RemoveConst: Do not use remove_const in specs. Consider using e.g. `stub_const`.
end