expect(foo).to receive(:bar).once
expect(foo).to have_received(:bar).exactly(2).times
