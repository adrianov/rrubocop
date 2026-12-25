raise Exception, 'msg'
      ^^^^^^^^^ Lint/RaiseException: Use `StandardError` over `Exception`.
raise Exception.new('x')
      ^^^^^^^^^ Lint/RaiseException: Use `StandardError` over `Exception`.
fail Exception
     ^^^^^^^^^ Lint/RaiseException: Use `StandardError` over `Exception`.
raise ::Exception
        ^^^^^^^^^ Lint/RaiseException: Use `StandardError` over `Exception`.
module Other
  def self.foo
    raise Exception
          ^^^^^^^^^ Lint/RaiseException: Use `StandardError` over `Exception`.
  end
end
