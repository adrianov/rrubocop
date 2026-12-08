expect(foo).to include(bar)
expect(foo).to be_a(Hash)
expect(foo).to be_an(Array)
expect(foo).to be_an_instance_of(String)
expect(foo).to be_within(0.1).of(1)
expect(foo).to be_include
expect(foo).to be_all { |x| x.even? }
