# Print 123
@demo-echo:
	echo '123'

# Print param
@demo-arg param="":
	echo "{{param}}"

# Print variadic
@demo-variadic *params:
	echo "{{params}}"

# Invoke private
@demo-private: _priv_recipy

# private
@_priv_recipy:
	echo 'inside private'
