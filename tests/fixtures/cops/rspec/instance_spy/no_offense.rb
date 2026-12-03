it do
  foo = instance_spy(Foo)
  expect(foo).to have_received(:bar)
end