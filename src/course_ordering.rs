#[derive(PartialEq, Clone)]
pub enum State{
    Unvisited, Visiting, Done,
}
//There are n courses labelled 0..n. Each pair [a, b]
//in prereqs means you must take b before a.
//Return an order that lets you take every course,
//or an empty Vec if that's impossible because there's a cycle.
pub fn find_order(n: usize, prereqs: &[[usize; 2]]) -> Vec<usize> {
    let mut order = Vec::new();
    let mut adj = vec![Vec::new();n];
    for &[a,b] in prereqs {
        adj[b].push(a);
    }
    let mut state = vec![State::Unvisited;n];
    for i in 0..n {
        if state[i] == State::Unvisited && !dfs(i, &adj, &mut state, &mut order){
            return Vec::new();
        }
    }
    order.reverse();
    order
}

fn dfs(node: usize, adj: &[Vec<usize>], state: &mut [State], order: &mut Vec<usize>)-> bool {
    match state[node] {
            // Unvisited => {
            //      *state[node] = Visiting;
            //      order.push(node);
            //  }
        State::Visiting => return false,
        State::Done => return true,
        State::Unvisited => {},
    }    
    state[node] = State::Visiting;
    for &next in &adj[node]{
        //we recurse seeking that tharr cycle
        //(cycle, cycle through the univeeeeeeeerse)
        if !dfs(next, adj, state, order){
            return false;
        }
    }

    state[node]=State::Done;
    order.push(node);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // Many orders can be valid, so check the result instead of comparing to a fixed answer.
    fn is_valid(n: usize, prereqs: &[[usize; 2]], order: &[usize]) -> bool {
        if order.len() != n { return false; }
        let mut pos = vec![usize::MAX; n];
        for (i, &c) in order.iter().enumerate() {
            if c >= n || pos[c] != usize::MAX { return false; } // out of range or duplicate
            pos[c] = i;
        }
        prereqs.iter().all(|&[a, b]| pos[b] < pos[a])
    }

    #[test] fn simple()       { let p = [[1, 0]]; assert!(is_valid(2, &p, &find_order(2, &p))); }
    #[test] fn diamond()      { let p = [[1, 0], [2, 0], [3, 1], [3, 2]]; assert!(is_valid(4, &p, &find_order(4, &p))); }
    #[test] fn no_prereqs()   { assert!(is_valid(3, &[], &find_order(3, &[]))); }
    #[test] fn single()       { assert_eq!(find_order(1, &[]), vec![0]); }
    #[test] fn two_cycle()    { assert!(find_order(2, &[[1, 0], [0, 1]]).is_empty()); }
    #[test] fn self_loop()    { assert!(find_order(1, &[[0, 0]]).is_empty()); }
    #[test] fn deep_cycle()   { assert!(find_order(4, &[[1, 0], [2, 1], [3, 2], [1, 3]]).is_empty()); }
    #[test] fn disconnected() { let p = [[1, 0], [3, 2]]; assert!(is_valid(5, &p, &find_order(5, &p))); }
    #[test] fn dup_edges()    { let p = [[1, 0], [1, 0]]; assert!(is_valid(2, &p, &find_order(2, &p))); }
}
