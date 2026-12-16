import sys

def row(s,a,p):
    return (p,4-p) if s==a else (4-p,p)

def reward(s,a,c):
    return 3*s-c*a

def solve(h,p,c):
    v=[0,0]
    for t in range(h):
        v=[max(reward(s,a,c)*4**(t+1)+sum(w*u for w,u in zip(row(s,a,p),v))
               for a in range(2))
           for s in range(2)]
    return v

def oracle(h,p,c,initial):
    def walk(policy,s,t):
        if t==0:
            return 0
        a=(policy>>(2*(t-1)+s))&1
        w=row(s,a,p)
        return reward(s,a,c)*4**t + w[0]*walk(policy,0,t-1)+w[1]*walk(policy,1,t-1)
    return max(walk(k,initial,h) for k in range(1<<(2*h)))

if __name__=='__main__':
    if '--test' in sys.argv:
        count=0
        for h in range(5):
            for p in range(5):
                for c in range(-2,4):
                    for s,v in enumerate(solve(h,p,c)):
                        assert v==oracle(h,p,c,s)
                        count+=1
        print(f'{count} exact comparisons passed')
    else:
        print('scaled values:',*solve(3,3,1),'denominator: 64')
