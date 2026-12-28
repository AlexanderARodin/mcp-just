# TODO: upgrade version
#set no-cd := true

# # # # # # # # # # # # # # # # # # # # #
# print targets list
@help:
	just -f "{{justfile()}}" --list --list-submodules

# # # # # # # # # # # # # # # # # # # # #

@check-it: test1 test2

@test1:
	echo '1'
	cargo run -- \
		--debug \
		--justfile crates/just-runner/assets/demo-tools.just
@test2:
	echo '1'
	cargo run -- \
		--debug \
		--justfile 'jj.ff'



# # # # # # # # # # # # # # # # # # # # #
# # # # # # # # # # # # # # # # # # # # #
# System metadata evaluated once at startup
host := `hostname -s`
user := `id -un`

# Full sync with remote repo
@sync: _pre_sync _commitall _pull _push
	# TODO: upgrade version
	#echo '<-- (\{\{recipe_name()\}\})'
@_pre_sync:
	echo '--> (sync)'

# Pull changes from remote
@_pull:
    echo '--> PULL from GitHub..'
    git pull
# Push local commits to remote
@_push:
    echo '--> PUSH to GitHub..'
    git push
# Commit staged changes if index is not empty
@_commitall: _addall
    echo '--> COMMIT if differs..'
    if ! git diff --cached --quiet; then \
        git commit \
            -m "sync [{{user}}@{{host}}]" \
            -m "$(git status -s)"; \
    else \
        echo '--- nothing to commit'; \
    fi
# Stage all changes in working tree
@_addall:
    echo '--> ADD-ALL..'
    git add .

