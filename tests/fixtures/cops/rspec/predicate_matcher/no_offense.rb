expect(foo).to be_something
# Strict: true (default) — be(true) is allowed, not an offense
expect(result.success?).to be(true)
expect(result.failure?).to be(false)
expect(result.value!.all? { topic == _1[:topic] }).to be_truthy
