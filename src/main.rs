use git2::Repository;

fn main() {
    let repo = match Repository::discover(".") {
        Ok(repo) => repo,
        Err(e) => panic!("Error: {}! Unable to open repository in this directory.", e),
    };
    let remotes = match repo.remotes() {
        Ok(remotes) => remotes,
        Err(e) => panic!("Error: {}! Unable to find remotes.", e),
    };
    println!("Remote Count: {:#?}", remotes.len());
}
