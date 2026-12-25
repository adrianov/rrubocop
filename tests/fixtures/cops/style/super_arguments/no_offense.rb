# frozen_string_literal: true

def m(a, b)
  super(a)
end

def m(a, b)
  super()
end

def m(a, b)
  super
end

def method(*args, **kwargs, &block)
  super(*args)
end

def method(&block)
  block ||= proc { 'fallback' }
  super(&block)
end

def m(a)
  bar do
    super(a)
  end
end

def m(a, b)
  super(b, a)
end
