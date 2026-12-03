expect { run }.not_to change(Foo, :bar)
expect { run }.to change(Foo, :bar).by(1)