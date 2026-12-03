expect(foo).to receive(:bar).exactly(1).times
                             ^^^^^^^^^ RSpec/ReceiveCounts: Use `.once` instead of `exactly(1).times`.
