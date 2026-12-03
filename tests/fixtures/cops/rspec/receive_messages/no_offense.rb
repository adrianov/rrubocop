before do
  allow(Service).to receive_messages(foo: bar, baz: qux)
end