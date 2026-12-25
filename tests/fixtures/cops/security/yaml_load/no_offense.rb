config = YAML.safe_load("--- !ruby/object:Foo {}", [Foo])

config = YAML.load_file("x.yml")

config = YAML.dump(foo)

settings = Psych.load(text)

klass = YAML

config = klass.load(text)
