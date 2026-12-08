before do
  allow(Service).to receive_messages(foo: bar, baz: qux)
  allow(message).to receive(:respond_to?).with(:key).and_return(true)
  allow(message).to receive(:key).and_return(message_key)
end
