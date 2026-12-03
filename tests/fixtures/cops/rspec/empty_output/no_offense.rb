expect { foo }.not_to output.to_stdout
expect { bar }.to output('x').to_stderr