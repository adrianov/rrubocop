it do
  foo = instance_double(Foo).as_null_object
        ^^^^^^^^^^^^^^^ RSpec/InstanceSpy: Use `instance_spy` when you check your double with `have_received`.
  expect(foo).to have_received(:bar)
end